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
// @package   kampus-reports
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! Removing what was taken to a file: a file and what was asked go together or stay together, so none is left that nothing
//! points at, and one that cannot go does not hold the others.

use kampus_access::PrincipalId;
use kampus_common::{Error, ErrorKind, Result};
use kampus_files::{FileId, Files};
use kampus_module::ServiceContext;
use uuid::Uuid;

use crate::{Reports, sql};

/// How many go in one transaction.
const PART: i64 = 200;

/// The answer of taking a file away, for which one that is gone already is as good.
pub(super) fn without(taken: Result<()>) -> Result<()> {
    match taken {
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(()),
        taken => taken,
    }
}

impl Reports {
    /// Removes the files whose week ended, with what was asked; returns how many.
    ///
    /// # Errors
    ///
    /// The first one of those that could not go, which stay as they were, once all the others went.
    pub async fn expire_exports(&self, services: &ServiceContext) -> Result<u64> {
        self.remove_every(
            &services.service::<Files>()?,
            "$1::uuid is null and state <> 'pending' and expires_at < now()",
            None,
        )
        .await
    }

    /// Removes the files somebody asked for, with what was asked; returns how many.
    ///
    /// # Errors
    ///
    /// Those of [`Reports::expire_exports`].
    pub(crate) async fn remove_exports_of(&self, person: PrincipalId, files: &Files) -> Result<u64> {
        self.remove_every(files, "requested_by = $1", Some(person.as_uuid()))
            .await
    }

    /// Removes those a condition finds, by parts; the ones of a part that could not go are tried each apart.
    async fn remove_every(&self, files: &Files, which: &str, person: Option<Uuid>) -> Result<u64> {
        let mut removed = 0;
        let mut refused: Option<Error> = None;
        let mut after = Uuid::nil();
        loop {
            let part: Vec<Uuid> = sqlx::query_scalar(sql(format!(
                "select id from {} where {which} and id > $2 order by id limit {PART}",
                self.table("export")
            )))
            .bind(person)
            .bind(after)
            .fetch_all(self.db.pool())
            .await
            .map_err(kampus_db::classify)?;
            let Some(last) = part.last() else { break };
            after = *last;
            if let Ok(gone) = self.remove_among(files, &part).await {
                removed += gone;
                continue;
            }
            for one in &part {
                match self.remove_among(files, std::slice::from_ref(one)).await {
                    Ok(gone) => removed += gone,
                    Err(error) => refused = refused.or(Some(error)),
                }
            }
        }
        refused.map_or(Ok(removed), Err)
    }

    /// Removes some with their files: all of them, or none.
    async fn remove_among(&self, files: &Files, ids: &[Uuid]) -> Result<u64> {
        let mut tx = self.db.begin().await?;
        let gone: Vec<Option<Uuid>> = sqlx::query_scalar(sql(format!(
            "delete from {} where id = any($1) returning file_id",
            self.table("export")
        )))
        .bind(ids)
        .fetch_all(&mut *tx)
        .await
        .map_err(kampus_db::classify)?;
        for file in gone.iter().flatten() {
            without(files.detach_in(&mut tx, FileId::from_uuid(*file)).await)?;
        }
        tx.commit().await.map_err(kampus_db::classify)?;
        Ok(u64::try_from(gone.len()).unwrap_or(u64::MAX))
    }
}
