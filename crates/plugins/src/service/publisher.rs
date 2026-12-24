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
// @package   kampus-plugins
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The publishers a campus trusts: a name and the public key their packages are signed with. A name may have several
//! keys, so that a publisher changes its key without a gap.

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use kampus_access::{Acting, Actor};
use kampus_common::{Error, FieldError, Result, Timestamp};
use serde_json::json;
use sqlx::Row;
use sqlx::postgres::PgRow;

use crate::events::{PUBLISHER_ADDED, PUBLISHER_REMOVED};
use crate::model::NewPublisher;
use crate::{Plugins, Publisher, PublisherId, sql};

/// A publisher from its row.
fn publisher(row: &PgRow) -> Publisher {
    Publisher {
        id: PublisherId::from_uuid(row.get("id")),
        name: row.get("name"),
        key: STANDARD.encode(row.get::<Vec<u8>, _>("key")),
        added_at: Timestamp::from_offset_date_time(row.get("added_at")),
    }
}

/// Whether a text names a publisher: domains, or a few words.
fn is_name(text: &str) -> bool {
    (1..=120).contains(&text.chars().count())
        && text.trim() == text
        && text
            .chars()
            .all(|c| c.is_alphanumeric() || matches!(c, ' ' | '.' | '-' | '_' | '&' | ','))
}

impl Plugins {
    /// The publishers the campus trusts, by name.
    ///
    /// # Errors
    ///
    /// `permission_denied` without `plugins.manage`.
    pub async fn publishers(&self, actor: &Actor) -> Result<Vec<Publisher>> {
        self.require_manager(actor).await?;
        let rows = sqlx::query(sql(format!(
            "select id, name, key, added_at from {} order by name, id",
            self.table("publisher")
        )))
        .fetch_all(self.0.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        Ok(rows.iter().map(publisher).collect())
    }

    /// Trusts a publisher from now on.
    ///
    /// # Errors
    ///
    /// `permission_denied` without `plugins.manage` or a recent sign-in, `validation` (`plugins.publisher_invalid`) for a name or a key that
    /// is not one, `conflict` (`plugins.key_known`) for a key that is there.
    pub async fn trust(&self, acting: &Acting, new: NewPublisher) -> Result<Publisher> {
        self.require_deciding(acting).await?;
        let key: Option<[u8; 32]> = STANDARD
            .decode(new.key.trim())
            .ok()
            .and_then(|k| k.try_into().ok());
        let mut wrong = Vec::new();
        if !is_name(&new.name) {
            wrong.push(FieldError::new("name", "name"));
        }
        let Some(key) = key.filter(|_| wrong.is_empty()) else {
            if key.is_none() {
                wrong.push(FieldError::new("key", "key"));
            }
            return Err(Error::validation("plugins.publisher_invalid", wrong));
        };
        let mut tx = self.0.db.begin().await?;
        let row = sqlx::query(sql(format!(
            "insert into {} (id, name, key) values ($1, $2, $3) on conflict (key) do nothing
             returning id, name, key, added_at",
            self.table("publisher")
        )))
        .bind(PublisherId::generate().as_uuid())
        .bind(&new.name)
        .bind(&key[..])
        .fetch_optional(&mut *tx)
        .await
        .map_err(kampus_db::classify)?
        .ok_or_else(|| Error::conflict("plugins.key_known"))?;
        let added = publisher(&row);
        let payload = json!({ "publisher": added.id, "name": added.name });
        self.tell_in(&mut tx, PUBLISHER_ADDED, Some(&acting.actor), payload)
            .await?;
        tx.commit().await.map_err(kampus_db::classify)?;
        Ok(added)
    }

    /// Trusts a publisher no more. Its plugins go on as they are; nothing new signed with its key is taken.
    ///
    /// # Errors
    ///
    /// `permission_denied` without `plugins.manage`, `not_found` for an unknown publisher.
    pub async fn distrust(&self, actor: &Actor, id: PublisherId) -> Result<()> {
        self.require_manager(actor).await?;
        let mut tx = self.0.db.begin().await?;
        let name: String = sqlx::query_scalar(sql(format!(
            "delete from {} where id = $1 returning name",
            self.table("publisher")
        )))
        .bind(id.as_uuid())
        .fetch_optional(&mut *tx)
        .await
        .map_err(kampus_db::classify)?
        .ok_or_else(|| Error::not_found("plugins.publisher_not_found"))?;
        let payload = json!({ "publisher": id, "name": name });
        self.tell_in(&mut tx, PUBLISHER_REMOVED, Some(actor), payload)
            .await?;
        tx.commit().await.map_err(kampus_db::classify)
    }
}
