// ------------------------------------------------------------------------------
//
//     _  __    _    __  __ ____  _   _ ____
//    | |/ /   / \  |  \/  |  _ \| | | / ___|
//    | ' /   / _ \ | |\/| | |_) | | | \___ \
//    | . \  / ___ \| |  | |  __/| |_| |___) |
//    |_|\_\/_/   \_\_|  |_|_|    \___/|____/
//
//    Knowledge Academic Modular Platform for Universal Study
//
// ------------------------------------------------------------------------------
//
// This file is part of Kampus - https://github.com/didactika/kampus
//
// Kampus is free software: you can redistribute it and/or modify it under the terms of the
// GNU Affero General Public License as published by the Free Software Foundation, either
// version 3 of the License, or (at your option) any later version.
//
// Kampus is distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY; without
// even the implied warranty of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License along with Kampus.
// If not, see <https://www.gnu.org/licenses/>.
//
// @package   kampus-access
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------
//! "View as": the session of a browser sees a scope and its descendants as a role, read-only, until the person leaves,
//! the time runs out or the session of the browser ends. Starting and ending it is recorded.

use kampus_common::{Error, Result, Timestamp};
use serde::Serialize;
use serde_json::json;
use sqlx::postgres::PgRow;
use sqlx::{PgConnection, Row};

use crate::events::{VIEW_AS_ENDED, VIEW_AS_STARTED};
use crate::permissions::VIEW_AS;
use crate::service::history::Told;
use crate::{
    Access, Acting, Actor, AllowanceKind, BrowserSession, PrincipalId, RoleId, ScopeId, ScopeKind, ViewAsId,
    sql,
};

/// How long a scope is seen as a role at most.
pub const VIEW_AS_LASTS: time::Duration = time::Duration::hours(1);

/// A role a scope may be seen as.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct ViewAsRole {
    /// The role.
    pub id: RoleId,
    /// Its short name, unique in its campus.
    pub short_name: String,
    /// The template it was made from.
    pub template: String,
}

/// A scope seen as a role by the session of a browser.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct ViewAs {
    /// The "view as" session.
    pub id: ViewAsId,
    /// The scope seen, with everything below it.
    pub scope: ScopeId,
    /// The kind of the scope.
    pub kind: ScopeKind,
    /// The role it is seen as.
    pub role: ViewAsRole,
    /// When it started.
    pub started_at: Timestamp,
    /// When it ends by itself.
    pub expires_at: Timestamp,
}

/// The session of the browser of a signed-in person, which is what sees a scope as a role.
///
/// # Errors
///
/// `permission_denied` (`access.token_personal`) with an API token, `unauthenticated` (`access.sign_in_required`)
/// without a session.
fn of_a_browser(acting: &Acting) -> Result<(PrincipalId, BrowserSession)> {
    if acting.carried.is_some() {
        return Err(Error::permission_denied("access.token_personal"));
    }
    match (acting.actor, acting.session) {
        (Actor::Principal(principal) | Actor::ViewAs(principal, _), Some(session)) => {
            Ok((principal, session))
        }
        _ => Err(Error::unauthenticated("access.sign_in_required")),
    }
}

/// A role, from a row of its columns.
fn role_of(row: &PgRow) -> ViewAsRole {
    ViewAsRole {
        id: RoleId::from_uuid(row.get("role_id")),
        short_name: row.get("short_name"),
        template: row.get("template"),
    }
}

impl Access {
    /// The roles the actor may see a scope as, by short name; none for whoever may not see it as another role.
    ///
    /// # Errors
    ///
    /// `not_found` for an unknown scope, `unavailable` when the database fails.
    pub async fn view_as_roles(&self, actor: &Actor, scope: ScopeId) -> Result<Vec<ViewAsRole>> {
        let mut conn = self.db.pool().acquire().await.map_err(kampus_db::classify)?;
        let decision = self.evaluate(&mut conn, actor, VIEW_AS, scope, false).await?;
        if !decision.allowed {
            return Ok(Vec::new());
        }
        let held: Vec<uuid::Uuid> = decision.grants.iter().map(|g| g.role.as_uuid()).collect();
        let rows = sqlx::query(sql(format!(
            "select distinct r.id as role_id, r.short_name, t.code as template
             from {} a join {} r on r.id = a.target_role_id join {} t on t.id = r.template_id
             where a.role_id = any($1) and a.kind = 'view_as' order by r.short_name",
            self.table("role_allowance"),
            self.table("role"),
            self.table("role_template")
        )))
        .bind(&held)
        .fetch_all(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        Ok(rows.iter().map(role_of).collect())
    }

    /// Starts seeing a scope as a role from the session of a browser; needs `access.view_as` in it, an allowance for
    /// the role and a recent sign-in. What the session saw as another role before ends. Checks made with
    /// [`Actor::ViewAs`] and the returned session then read as that role only, for [`VIEW_AS_LASTS`] or as long as
    /// the session of the browser lasts, if that is less.
    ///
    /// # Errors
    ///
    /// `permission_denied` without the permission or the allowance, with an API token (`access.token_personal`) and
    /// without a recent sign-in (`access.step_up_required`), `unauthenticated` without a session, `conflict`
    /// (`access.view_as_open`) for someone who already sees as another role.
    pub async fn start_view_as(&self, acting: &Acting, scope: ScopeId, role: RoleId) -> Result<ViewAs> {
        let (principal, browser) = of_a_browser(acting)?;
        if matches!(acting.actor, Actor::ViewAs(..)) {
            return Err(Error::conflict("access.view_as_open"));
        }
        let now = self.now();
        if browser.proven_until < now {
            return Err(Error::permission_denied("access.step_up_required"));
        }
        let mut tx = self.db.begin().await?;
        self.require_with_allowance(
            &mut tx,
            &acting.actor,
            VIEW_AS,
            scope,
            role,
            AllowanceKind::ViewAs,
        )
        .await?;
        self.end_views_in(&mut tx, principal, browser.id, None).await?;
        let expires =
            (now.as_offset_date_time() + VIEW_AS_LASTS).min(browser.expires_at.as_offset_date_time());
        let id = ViewAsId::generate();
        sqlx::query(sql(format!(
            "insert into {} (id, principal_id, browser_session, scope_id, role_id, started_at, expires_at)
             values ($1, $2, $3, $4, $5, $6, $7)",
            self.table("view_as_session")
        )))
        .bind(id.as_uuid())
        .bind(principal.as_uuid())
        .bind(browser.id)
        .bind(scope.as_uuid())
        .bind(role.as_uuid())
        .bind(now.as_offset_date_time())
        .bind(expires)
        .execute(&mut *tx)
        .await
        .map_err(kampus_db::classify)?;
        let expires_at = Timestamp::from_offset_date_time(expires);
        self.record(
            &mut tx,
            Some(principal),
            "view_as",
            &id.to_string(),
            None,
            Some(json!({ "scope": scope, "role": role })),
        )
        .await?;
        let told = Told {
            code: VIEW_AS_STARTED,
            scope,
            actor: Some(principal),
            object: id.as_uuid(),
            payload: json!({ "session": id, "scope": scope, "role": role, "expires_at": expires_at }),
        };
        self.tell(&mut tx, told).await?;
        let started = self
            .open_view_in(&mut tx, principal, browser.id)
            .await?
            .ok_or_else(|| Error::internal("access.view_as_unread"))?;
        tx.commit().await.map_err(kampus_db::classify)?;
        Ok(started)
    }

    /// What the session of a browser sees as another role now, if anything.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn viewing(&self, principal: PrincipalId, browser: uuid::Uuid) -> Result<Option<ViewAsId>> {
        sqlx::query_scalar::<_, uuid::Uuid>(sql(format!(
            "select id from {} where browser_session = $1 and principal_id = $2 and ended_at is null and expires_at > $3
             limit 1",
            self.table("view_as_session")
        )))
        .bind(browser)
        .bind(principal.as_uuid())
        .bind(self.now().as_offset_date_time())
        .fetch_optional(self.db.pool())
        .await
        .map(|id| id.map(ViewAsId::from_uuid))
        .map_err(kampus_db::classify)
    }

    /// What the session of the browser of a request sees as another role now, to tell the person.
    ///
    /// # Errors
    ///
    /// `not_found` (`access.view_as_not_found`) when it sees nothing as another role, and the errors of a request
    /// that comes from no browser, as [`Access::start_view_as`].
    pub async fn view_as(&self, acting: &Acting) -> Result<ViewAs> {
        let (principal, browser) = of_a_browser(acting)?;
        let mut conn = self.db.pool().acquire().await.map_err(kampus_db::classify)?;
        self.open_view_in(&mut conn, principal, browser.id)
            .await?
            .ok_or_else(|| Error::not_found("access.view_as_not_found"))
    }

    /// Stops the session of a browser seeing a scope as a role.
    ///
    /// # Errors
    ///
    /// `not_found` (`access.view_as_not_found`) when the session does not see that scope as a role, and the errors of a
    /// request that comes from no browser, as [`Access::start_view_as`].
    pub async fn end_view_as(&self, acting: &Acting, scope: ScopeId) -> Result<()> {
        let (principal, browser) = of_a_browser(acting)?;
        let mut tx = self.db.begin().await?;
        if self
            .end_views_in(&mut tx, principal, browser.id, Some(scope))
            .await?
            == 0
        {
            return Err(Error::not_found("access.view_as_not_found"));
        }
        tx.commit().await.map_err(kampus_db::classify)
    }

    /// Ends what the session of a browser sees as another role, as that session ends; nothing when it sees nothing so.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn end_view_as_of_in(
        &self,
        conn: &mut PgConnection,
        principal: PrincipalId,
        browser: uuid::Uuid,
    ) -> Result<()> {
        self.end_views_in(conn, principal, browser, None).await.map(drop)
    }

    /// The open "view as" session of the session of a browser.
    async fn open_view_in(
        &self,
        conn: &mut PgConnection,
        principal: PrincipalId,
        browser: uuid::Uuid,
    ) -> Result<Option<ViewAs>> {
        let row = sqlx::query(sql(format!(
            "select v.id, v.scope_id, s.kind, v.role_id, r.short_name, t.code as template, v.started_at, v.expires_at
             from {} v join {} s on s.id = v.scope_id join {} r on r.id = v.role_id
             join {} t on t.id = r.template_id
             where v.browser_session = $1 and v.principal_id = $2 and v.ended_at is null and v.expires_at > $3
             limit 1",
            self.table("view_as_session"),
            self.table("scope"),
            self.table("role"),
            self.table("role_template")
        )))
        .bind(browser)
        .bind(principal.as_uuid())
        .bind(self.now().as_offset_date_time())
        .fetch_optional(conn)
        .await
        .map_err(kampus_db::classify)?;
        row.map(|row| {
            Ok(ViewAs {
                id: ViewAsId::from_uuid(row.get("id")),
                scope: ScopeId::from_uuid(row.get("scope_id")),
                kind: row.get::<String, _>("kind").parse()?,
                role: role_of(&row),
                started_at: Timestamp::from_offset_date_time(row.get("started_at")),
                expires_at: Timestamp::from_offset_date_time(row.get("expires_at")),
            })
        })
        .transpose()
    }

    /// Ends what the session of a browser sees as another role, all of it or only a scope, recording and telling each.
    /// One whose time ran out ended already.
    async fn end_views_in(
        &self,
        conn: &mut PgConnection,
        principal: PrincipalId,
        browser: uuid::Uuid,
        only: Option<ScopeId>,
    ) -> Result<usize> {
        let rows = sqlx::query(sql(format!(
            "update {} set ended_at = greatest($3, started_at + interval '1 microsecond')
             where browser_session = $1 and principal_id = $2 and ended_at is null and expires_at > $3
                 and ($4::uuid is null or scope_id = $4)
             returning id, scope_id, role_id",
            self.table("view_as_session")
        )))
        .bind(browser)
        .bind(principal.as_uuid())
        .bind(self.now().as_offset_date_time())
        .bind(only.map(|scope| scope.as_uuid()))
        .fetch_all(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        for row in &rows {
            let id = ViewAsId::from_uuid(row.get("id"));
            let scope = ScopeId::from_uuid(row.get("scope_id"));
            let role = RoleId::from_uuid(row.get("role_id"));
            self.record(
                &mut *conn,
                Some(principal),
                "view_as",
                &id.to_string(),
                Some(json!("open")),
                Some(json!("ended")),
            )
            .await?;
            let told = Told {
                code: VIEW_AS_ENDED,
                scope,
                actor: Some(principal),
                object: id.as_uuid(),
                payload: json!({ "session": id, "scope": scope, "role": role }),
            };
            self.tell(&mut *conn, told).await?;
        }
        Ok(rows.len())
    }
}
