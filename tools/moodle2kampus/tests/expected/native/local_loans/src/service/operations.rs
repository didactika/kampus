// This file is part of local_loans, a plugin of Kampus.
//
// Converted from local_loans 1.2.0 (2026050102) with moodle2kampus on 2026-12-24, which changed it.
//
// Copyright 2026 Example Workshop <workshop@example.org>
//
// This program is free software: you can redistribute it and/or modify it under the terms of the
// GNU General Public License as published by the Free Software Foundation, version 3 of
// the License, or (at your option) any later version. It comes WITHOUT ANY WARRANTY; without even the implied
// warranty of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the licence for more details:
// <https://www.gnu.org/licenses/>.
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! What the operations of the API do.

use kampus_access::Actor;
use kampus_common::{Error, Result};
use kampus_events::Publish;
use serde_json::json;
use uuid::Uuid;

use crate::db::rows::ItemRow;
use crate::model::messages;
use crate::support::{later, person};

use crate::{Loans, sql};

impl Loans {
    /// The things a course lends.
    ///
    /// A draft of `local_loans\external\get_items::execute` (line 46 of `classes/external/get_items.php`): read one
    /// against the other before it is used.
    ///
    /// # Errors
    ///
    /// `not_found` for an unknown course; `permission_denied` for who is not let into the course; `permission_denied`
    /// without the permission `view`.
    pub async fn get_items(
        &self,
        actor: &Actor,
        asked: &messages::GetItems,
    ) -> Result<Vec<messages::GetItemsAnswerEntry>> {
        let context = self.course_scope(asked.course_id).await?;
        self.enter(actor, context).await?;
        self.require(actor, crate::permissions::VIEW, context).await?;
        let mut answer = Vec::<messages::GetItemsAnswerEntry>::new();
        for item in self.manager_get_items(asked.course_id).await? {
            answer.push(messages::GetItemsAnswerEntry {
                id: item.id,
                code: item.code.clone(),
                name: item.name.clone(),
                price: item.price,
                visible: item.visible,
            });
        }
        Ok(answer.clone())
    }

    /// Lends something to a person.
    ///
    /// A draft of `local_loans\external\lend::execute` (line 48 of `classes/external/lend.php`): read one against the
    /// other before it is used.
    ///
    /// # Errors
    ///
    /// `conflict` (`local_loans.notenrolled`) when the plugin refuses it; `not_found` (`local_loans.item_missing`)
    /// when it is not there; `not_found` for an unknown course; `permission_denied` for who is not let into the
    /// course; `permission_denied` without the permission `manage`; `unauthenticated` for somebody who is not signed
    /// in.
    pub async fn lend(&self, actor: &Actor, asked: &messages::Lend) -> Result<messages::LendAnswer> {
        let item = sqlx::query_as::<_, ItemRow>(sql(format!(
            "select {} from {} where id = $1",
            ItemRow::COLUMNS,
            self.table("item")
        )))
        .bind(asked.item_id)
        .fetch_optional(self.db.pool())
        .await
        .map_err(kampus_db::classify)?
        .ok_or_else(|| Error::not_found("local_loans.item_missing"))?;
        let context = self.course_scope(item.course_id).await?;
        self.enter(actor, context).await?;
        self.require(actor, crate::permissions::MANAGE, context).await?;
        if !self.takes_part(item.course_id, asked.account_id).await? {
            return Err(Error::conflict("local_loans.notenrolled"));
        }
        let loan_id = Uuid::now_v7();
        let mut tx = self.db.begin().await?;
        sqlx::query(sql(format!(
            "insert into {} (id, item_id, account_id, lent_at, due_at) values ($1, $2, $3, $4, $5)",
            self.table("loan")
        )))
        .bind(loan_id)
        .bind(item.id)
        .bind(asked.account_id)
        .bind(self.now().as_offset_date_time())
        .bind(Some(later(self.now(), asked.days.saturating_mul(86_400))).map(|at| at.as_offset_date_time()))
        .execute(&mut *tx)
        .await
        .map_err(kampus_db::classify)?;
        self.publish_in(
            &mut tx,
            Publish {
                scope: Some(context.as_uuid()),
                actor: Some(person(actor)?),
                ..Publish::new(
                    crate::events::ITEM_LENT,
                    Some(loan_id),
                    json!({ "item": item.id, "account": asked.account_id }),
                )
            },
        )
        .await?;
        tx.commit().await.map_err(kampus_db::classify)?;
        Ok(messages::LendAnswer { id: loan_id })
    }
}
