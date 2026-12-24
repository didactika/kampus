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
// @package   kampus-customise
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! Terminology: the words of each module's domain, which a scope renames per language; the word of the
//! nearest scope that renames it applies, unless a scope above locks its own.

use kampus_access::{Actor, ScopeId};
use kampus_common::{Error, FieldError, Result};
use kampus_module::Gender;
use serde_json::{Value, json};
use sqlx::Row;

use super::{SetIn, choose, is_language_tag, principal};
use crate::permissions::TERM_MANAGE;
use crate::{Customise, Origin, Term, Wording, sql};

/// The longest form of a term, in characters.
const MAX_FORM: usize = 100;

/// The word for one, the word for several and the gender.
type Forms = (String, String, Option<Gender>);

/// The words a scope of the path sets for a term.
type SetForms = SetIn<Forms>;

/// The declared forms of a term in a language, or in its first language.
fn declared(forms: &Value, language: &str) -> Option<Forms> {
    let all = forms.as_array()?;
    let chosen = all
        .iter()
        .find(|f| f.get("language").and_then(Value::as_str) == Some(language))
        .or_else(|| all.first())?;
    Some((
        chosen.get("singular")?.as_str()?.to_owned(),
        chosen.get("plural")?.as_str()?.to_owned(),
        chosen
            .get("gender")
            .and_then(Value::as_str)
            .and_then(Gender::read),
    ))
}

impl Customise {
    /// The word for a term in a scope and a language, with where it came from.
    ///
    /// # Errors
    ///
    /// `not_found` (`customise.term_unknown`) for a term no module declares, `not_found` for an unknown
    /// scope.
    pub async fn term(&self, code: &str, scope: ScopeId, language: &str) -> Result<Term> {
        self.terms_where(scope, language, Some(code))
            .await?
            .pop()
            .ok_or_else(|| Error::not_found("customise.term_unknown").with_param("code", code.to_owned()))
    }

    /// Every declared term in a scope and a language, by code, each with the word that applies there and
    /// where it came from.
    ///
    /// # Errors
    ///
    /// `not_found` for an unknown scope.
    pub async fn terms(&self, scope: ScopeId, language: &str) -> Result<Vec<Term>> {
        self.terms_where(scope, language, None).await
    }

    /// The terms a code selects, or all, resolved in a scope and a language in one read.
    async fn terms_where(&self, scope: ScopeId, language: &str, code: Option<&str>) -> Result<Vec<Term>> {
        let mut conn = self.db.pool().acquire().await.map_err(kampus_db::classify)?;
        let depths = self.depths(&mut conn, scope).await?;
        let ids: Vec<uuid::Uuid> = depths.keys().copied().collect();
        let rows = sqlx::query(sql(format!(
            "select t.code, t.forms, o.scope_id, o.singular, o.plural, o.gender, o.locked from {} t
             left join {} o on o.term_code = t.code and o.language_code = $1 and o.scope_id = any($2)
             where t.retired_at is null and ($3::text is null or t.code = $3) order by t.code",
            self.table("term"),
            self.table("term_override")
        )))
        .bind(language)
        .bind(&ids)
        .bind(code)
        .fetch_all(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        let mut terms: Vec<(String, Value, Vec<SetForms>)> = Vec::new();
        for row in &rows {
            let code: String = row.get("code");
            if terms.last().is_none_or(|(c, ..)| *c != code) {
                terms.push((code, row.get("forms"), Vec::new()));
            }
            if let (Some(id), Some(last)) = (row.get::<Option<uuid::Uuid>, _>("scope_id"), terms.last_mut()) {
                last.2.push((
                    depths.get(&id).copied().unwrap_or(i32::MAX),
                    ScopeId::from_uuid(id),
                    (
                        row.get("singular"),
                        row.get("plural"),
                        row.get::<Option<String>, _>("gender")
                            .and_then(|gender| Gender::read(&gender)),
                    ),
                    row.get("locked"),
                ));
            }
        }
        terms
            .into_iter()
            .map(|(code, forms, set)| {
                let own = declared(&forms, language)
                    .ok_or_else(|| Error::internal("customise.term_without_forms"))?;
                let of_own = own.2;
                let ((singular, plural, gender), origin) = choose(set).unwrap_or((own, Origin::Declared));
                Ok(Term {
                    code,
                    language: language.to_owned(),
                    singular,
                    plural,
                    gender: gender.or(of_own),
                    origin,
                })
            })
            .collect()
    }

    /// Renames a term in a scope and a language, locked or not; needs `customise.term.manage` there.
    ///
    /// # Errors
    ///
    /// `not_found` for an unknown term, `validation` (`customise.term_invalid`) for empty or long forms or a language
    /// that is not a tag,
    /// `permission_denied` without the permission, `conflict` (`customise.locked_above`) below a scope
    /// that locks it.
    pub async fn rename_term(
        &self,
        actor: &Actor,
        code: &str,
        scope: ScopeId,
        language: &str,
        wording: impl Into<Wording<'_>>,
        locked: bool,
    ) -> Result<Term> {
        let Wording {
            singular,
            plural,
            gender,
        } = wording.into();
        let (singular, plural) = (singular.trim(), plural.trim());
        let mut problems = Vec::new();
        if !is_language_tag(language) {
            problems.push(FieldError::new("language", "language"));
        }
        for (name, form) in [("singular", singular), ("plural", plural)] {
            if form.is_empty() || form.chars().count() > MAX_FORM {
                problems.push(FieldError::new(name, "length"));
            }
        }
        if !problems.is_empty() {
            return Err(Error::validation("customise.term_invalid", problems));
        }
        self.access.require(actor, TERM_MANAGE, scope).await?;
        let current = self.term(code, scope, language).await?;
        if let Origin::Scope {
            scope: at,
            locked: true,
        } = current.origin
            && at != scope
        {
            return Err(Error::conflict("customise.locked_above"));
        }
        let mut tx = self.db.begin().await?;
        sqlx::query(sql(format!(
            "insert into {} (term_code, scope_id, language_code, singular, plural, locked, gender)
             values ($1, $2, $3, $4, $5, $6, $7)
             on conflict (term_code, scope_id, language_code) do update set singular = excluded.singular,
             plural = excluded.plural, locked = excluded.locked, gender = excluded.gender, version = {}.version + 1",
            self.table("term_override"),
            self.table("term_override")
        )))
        .bind(code)
        .bind(scope.as_uuid())
        .bind(language)
        .bind(singular)
        .bind(plural)
        .bind(locked)
        .bind(gender.map(Gender::as_str))
        .execute(&mut *tx)
        .await
        .map_err(kampus_db::classify)?;
        self.record_in(
            &mut tx,
            "term",
            &format!("{code}/{language}"),
            scope,
            principal(actor),
            (
                Some(json!({ "singular": current.singular, "plural": current.plural, "gender": current.gender })),
                Some(json!({ "singular": singular, "plural": plural, "gender": gender, "locked": locked })),
            ),
        )
        .await?;
        tx.commit().await.map_err(kampus_db::classify)?;
        self.term(code, scope, language).await
    }

    /// Removes the word a scope set for a term, so it comes from above again.
    ///
    /// # Errors
    ///
    /// `permission_denied` without `customise.term.manage`.
    pub async fn reset_term(
        &self,
        actor: &Actor,
        code: &str,
        scope: ScopeId,
        language: &str,
    ) -> Result<Term> {
        self.access.require(actor, TERM_MANAGE, scope).await?;
        let mut tx = self.db.begin().await?;
        let removed = sqlx::query(sql(format!(
            "delete from {} where term_code = $1 and scope_id = $2 and language_code = $3",
            self.table("term_override")
        )))
        .bind(code)
        .bind(scope.as_uuid())
        .bind(language)
        .execute(&mut *tx)
        .await
        .map_err(kampus_db::classify)?
        .rows_affected();
        if removed > 0 {
            self.record_in(
                &mut tx,
                "term",
                &format!("{code}/{language}"),
                scope,
                principal(actor),
                (None, None),
            )
            .await?;
        }
        tx.commit().await.map_err(kampus_db::classify)?;
        self.term(code, scope, language).await
    }
}
