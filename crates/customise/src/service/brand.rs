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

//! The logo and the mark of a scope: images kept as files of the brand area, each set by a scope for itself and
//! what is below it, the nearest one applying.

use kampus_access::{Actor, ScopeId};
use kampus_common::{Error, Result};
use kampus_files::FileId;
use kampus_settings::Settings;
use serde::{Deserialize, Serialize};
use sqlx::Row;

use crate::permissions::THEME_MANAGE;
use crate::settings::customise::{NAME, PRODUCT};
use crate::settings::files::BRAND_AREA;
use crate::{Customise, sql};

/// A kind of asset of the brand.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, schemars::JsonSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum BrandKind {
    /// The logo, wide, at the head of pages and of mails.
    Logo,
    /// The mark, square, as the icon of the campus.
    Mark,
}

impl BrandKind {
    /// The kind as stored.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Logo => "logo",
            Self::Mark => "mark",
        }
    }
}

/// An asset of the brand that applies in a scope, with the scope that set it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct BrandAsset {
    /// What it is.
    pub kind: BrandKind,
    /// Its file.
    pub file: FileId,
    /// The scope that set it: the scope asked for or one above it.
    pub scope: ScopeId,
}

impl Customise {
    /// The name a scope goes by: that of its campus, or the one above it.
    ///
    /// # Errors
    ///
    /// `not_found` for an unknown scope, `unavailable` when the database fails.
    pub async fn name(&self, scope: ScopeId) -> Result<String> {
        let found = Settings::new(self.db.clone(), self.access.clone())
            .resolve(NAME, scope)
            .await?;
        Ok(match found.value.as_str().map(str::trim) {
            Some(name) if !name.is_empty() => name.to_owned(),
            _ => PRODUCT.to_owned(),
        })
    }

    /// The assets of the brand that apply in a scope: for each kind, the one of the nearest scope that sets it.
    ///
    /// # Errors
    ///
    /// `not_found` for an unknown scope, `unavailable` when the database fails.
    pub async fn brand(&self, scope: ScopeId) -> Result<Vec<BrandAsset>> {
        let mut conn = self.db.pool().acquire().await.map_err(kampus_db::classify)?;
        let depths = self.depths(&mut conn, scope).await?;
        let ids: Vec<uuid::Uuid> = depths.keys().copied().collect();
        let rows = sqlx::query(sql(format!(
            "select scope_id, kind, file_id from {} where scope_id = any($1)",
            self.table("brand_asset")
        )))
        .bind(&ids)
        .fetch_all(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        let mut nearest: std::collections::BTreeMap<BrandKind, (i32, BrandAsset)> =
            std::collections::BTreeMap::new();
        for row in &rows {
            let kind = match row.get::<String, _>("kind").as_str() {
                "logo" => BrandKind::Logo,
                _ => BrandKind::Mark,
            };
            let at: uuid::Uuid = row.get("scope_id");
            let depth = depths.get(&at).copied().unwrap_or(i32::MAX);
            let asset = BrandAsset {
                kind,
                file: FileId::from_uuid(row.get("file_id")),
                scope: ScopeId::from_uuid(at),
            };
            if nearest.get(&kind).is_none_or(|(d, _)| depth < *d) {
                nearest.insert(kind, (depth, asset));
            }
        }
        Ok(nearest.into_values().map(|(_, asset)| asset).collect())
    }

    /// Sets an asset of the brand of a scope from a file its uploader sent into the brand area, or takes it away
    /// with none; the file it replaces is deleted. Needs `customise.theme.manage` in the scope.
    ///
    /// # Errors
    ///
    /// `permission_denied` without the permission, `not_found` for a file that is not the actor's, `validation`
    /// (`files.area_mismatch`) for a file of another area, and `internal` without files.
    pub async fn set_brand_asset(
        &self,
        actor: &Actor,
        scope: ScopeId,
        kind: BrandKind,
        file: Option<FileId>,
    ) -> Result<()> {
        self.access.require(actor, THEME_MANAGE, scope).await?;
        let files = self
            .files
            .as_ref()
            .ok_or_else(|| Error::internal("customise.files_missing"))?;
        let mut tx = self.db.begin().await?;
        let old: Option<uuid::Uuid> = sqlx::query_scalar(sql(format!(
            "select file_id from {} where scope_id = $1 and kind = $2 for update",
            self.table("brand_asset")
        )))
        .bind(scope.as_uuid())
        .bind(kind.as_str())
        .fetch_optional(&mut *tx)
        .await
        .map_err(kampus_db::classify)?;
        if let Some(file) = file {
            files
                .attach_in(&mut tx, file, BRAND_AREA, crate::service::principal(actor))
                .await?;
            sqlx::query(sql(format!(
                "insert into {} (scope_id, kind, file_id) values ($1, $2, $3)
                 on conflict (scope_id, kind) do update set file_id = excluded.file_id",
                self.table("brand_asset")
            )))
            .bind(scope.as_uuid())
            .bind(kind.as_str())
            .bind(file.as_uuid())
            .execute(&mut *tx)
            .await
            .map_err(kampus_db::classify)?;
        } else {
            sqlx::query(sql(format!(
                "delete from {} where scope_id = $1 and kind = $2",
                self.table("brand_asset")
            )))
            .bind(scope.as_uuid())
            .bind(kind.as_str())
            .execute(&mut *tx)
            .await
            .map_err(kampus_db::classify)?;
        }
        if let Some(old) = old.filter(|old| Some(*old) != file.map(|f| f.as_uuid())) {
            files.detach_in(&mut tx, FileId::from_uuid(old)).await?;
        }
        tx.commit().await.map_err(kampus_db::classify)
    }
}
