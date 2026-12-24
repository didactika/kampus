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

//! Taking a package: everything about it is checked before anything of it is kept, and it runs nothing until an
//! administrator grants what it asks for.

use kampus_access::Actor;
use kampus_common::{Error, FieldError, Result};
use kampus_plugin_host::Package;
use kampus_plugin_host::package::MAX_PACKAGE;
use semver::Version;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use sqlx::{PgConnection, Row};

use super::migrate::checksums;
use super::projection;
use crate::settings::ALLOW_UNSIGNED;
use crate::{PluginDetail, Plugins, sql};

/// The error of a name that is of another plugin.
fn taken(component: &str) -> Error {
    Error::conflict("plugins.name_taken").with_param("component", component.to_owned())
}

/// What is known of the plugin a package is of.
struct Known {
    /// Who publishes it.
    publisher: String,
    /// Whether it is signed.
    signed: bool,
    /// The version that is installed.
    version: Option<String>,
}

impl Known {
    /// Whether a package may take the place of what is known of its plugin: from the same publisher, signed if it was,
    /// and newer. Whoever develops a plugin without signing it may send the same version again.
    fn may_be_followed_by(&self, package: &Package) -> Result<()> {
        let identity = &package.manifest.plugin;
        let signed = package.signature.is_some();
        if self.publisher != identity.publisher || (self.signed && !signed) {
            return Err(
                Error::conflict("plugins.publisher_changed").with_param("publisher", self.publisher.clone())
            );
        }
        let Some(installed) = &self.version else {
            return Ok(());
        };
        let newer = match (Version::parse(&identity.version), Version::parse(installed)) {
            (Ok(new), Ok(old)) => new > old || (new == old && !signed),
            _ => false,
        };
        if newer {
            Ok(())
        } else {
            Err(Error::conflict("plugins.version_older").with_param("installed", installed.clone()))
        }
    }
}

impl Plugins {
    /// Fails with `conflict` (`plugins.name_taken`) for the name of something built with the campus.
    pub(super) fn require_own_name(&self, component: &str) -> Result<()> {
        if self.0.modules.built().iter().any(|m| m.name == component) {
            return Err(taken(component));
        }
        Ok(())
    }

    /// Takes a package: the version it holds waits for an administrator to grant what it asks for. One that waited
    /// before for the same plugin gives it its place.
    ///
    /// # Errors
    ///
    /// `permission_denied` without `plugins.manage`; those of [`Package::read`] and of
    /// [`Host::load`](kampus_plugin_host::Host::load); `validation` (`plugins.unsigned`) for a package nobody signed
    /// where they are not taken, (`plugins.publisher_unknown`) for a key that is not of the publisher the package names
    /// and (`plugins.migration_changed`) for tables whose published steps changed; `conflict`: `plugins.name_taken` for
    /// the name of another plugin, `plugins.publisher_changed` for a plugin of another publisher, and
    /// `plugins.version_older` for one that is not newer than the one installed.
    pub async fn upload(&self, actor: &Actor, archive: Vec<u8>) -> Result<PluginDetail> {
        self.require_manager(actor).await?;
        if archive.len() > MAX_PACKAGE {
            return Err(Error::validation(
                "plugins.package_invalid",
                vec![FieldError::new("package", "length")],
            ));
        }
        let package = tokio::task::spawn_blocking(move || Package::read(&archive))
            .await
            .map_err(|_| Error::internal("plugins.package_unread"))??;
        let key = package.signature.as_ref().map(|s| &s.key[..]);
        self.trusted(&package.manifest.plugin.publisher, key).await?;
        let component = package.manifest.component();
        self.require_own_name(&component)?;
        let version = uuid::Uuid::now_v7();
        projection::check(version, &package.manifest, self.0.modules.built())?;
        self.host()?
            .load(
                package.manifest.clone(),
                package.component.clone(),
                package.manifest.requested().into_iter().collect(),
            )
            .await?;
        let mut tx = self.0.db.begin().await?;
        self.turn_in(&mut tx).await?;
        self.keep_in(&mut tx, version, &package).await?;
        tx.commit().await.map_err(kampus_db::classify)?;
        self.plugin(actor, &component).await
    }

    /// Checks that a package comes from who it says, as far as the campus asks.
    pub(super) async fn trusted(&self, publisher: &str, key: Option<&[u8]>) -> Result<()> {
        let Some(key) = key else {
            return if self.takes_unsigned().await? {
                Ok(())
            } else {
                Err(Error::validation(
                    "plugins.unsigned",
                    vec![FieldError::new("package", "signature")],
                ))
            };
        };
        let trusted: bool = sqlx::query_scalar(sql(format!(
            "select exists (select 1 from {} where key = $1 and name = $2)",
            self.table("publisher")
        )))
        .bind(key)
        .bind(publisher)
        .fetch_one(self.0.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        if trusted {
            Ok(())
        } else {
            Err(Error::validation(
                "plugins.publisher_unknown",
                vec![FieldError::new("publisher", "trusted")],
            )
            .with_param("publisher", publisher.to_owned()))
        }
    }

    /// Whether packages nobody signed are taken: in every campus, since a plugin runs in all of them.
    async fn takes_unsigned(&self) -> Result<bool> {
        let campuses = self.0.access.campuses().await?;
        for campus in &campuses {
            if self.0.settings.resolve(ALLOW_UNSIGNED, *campus).await?.value != Value::Bool(true) {
                return Ok(false);
            }
        }
        Ok(!campuses.is_empty())
    }

    /// Keeps a package as the version that waits.
    async fn keep_in(&self, conn: &mut PgConnection, version: uuid::Uuid, package: &Package) -> Result<()> {
        let manifest = &package.manifest;
        let (id, component) = (&manifest.plugin.id, manifest.component());
        let known = self.known_in(conn, id, &component).await?;
        if let Some(known) = known {
            known.may_be_followed_by(package)?;
        }
        self.steps_unchanged_in(conn, id, package).await?;
        let signed = package.signature.is_some();
        let kind = manifest.plugin.kind.as_str();
        sqlx::query(sql(format!(
            "insert into {} as p (id, component, type, publisher, signed, state) values ($1, $2, $3, $4, $5, 'waiting')
             on conflict (id) do update set changed_at = now(),
                 state = case when p.state = 'removed' then 'waiting' else p.state end",
            self.table("plugin")
        )))
        .bind(id)
        .bind(&component)
        .bind(kind)
        .bind(&manifest.plugin.publisher)
        .bind(signed)
        .execute(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        self.discard_in(conn, id).await?;
        sqlx::query(sql(format!(
            "insert into {} (id, plugin_id, state, version, publisher, key, digest, manifest, texts, icons)
             values ($1, $2, 'waiting', $3, $4, $5, $6, $7, $8, $9)",
            self.table("version")
        )))
        .bind(version)
        .bind(id)
        .bind(&manifest.plugin.version)
        .bind(&manifest.plugin.publisher)
        .bind(package.signature.as_ref().map(|s| &s.key[..]))
        .bind(&package.digest[..])
        .bind(json!(manifest))
        .bind(json!(package.texts))
        .bind(json!(package.icons))
        .execute(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        sqlx::query(sql(format!(
            "insert into {} (version_id, component, digest) values ($1, $2, $3)",
            self.table("package")
        )))
        .bind(version)
        .bind(&package.component)
        .bind(Sha256::digest(&package.component).as_slice())
        .execute(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        Ok(())
    }

    /// Deletes the version of a plugin that waits, when there is one; whether there was.
    pub(super) async fn discard_in(&self, conn: &mut PgConnection, id: &str) -> Result<bool> {
        Ok(sqlx::query(sql(format!(
            "delete from {} where plugin_id = $1 and state = 'waiting'",
            self.table("version")
        )))
        .bind(id)
        .execute(conn)
        .await
        .map_err(kampus_db::classify)?
        .rows_affected()
            > 0)
    }

    /// What is known of a plugin, once its name is free or its own.
    async fn known_in(&self, conn: &mut PgConnection, id: &str, component: &str) -> Result<Option<Known>> {
        let rows = sqlx::query(sql(format!(
            "select p.id, p.component, p.publisher, p.signed, v.version from {} p
             left join {} v on v.plugin_id = p.id and v.state = 'current' where p.id = $1 or p.component = $2",
            self.table("plugin"),
            self.table("version")
        )))
        .bind(id)
        .bind(component)
        .fetch_all(conn)
        .await
        .map_err(kampus_db::classify)?;
        let same = |r: &sqlx::postgres::PgRow| {
            r.get::<String, _>("id") == id && r.get::<String, _>("component") == component
        };
        if !rows.iter().all(same) {
            return Err(taken(component));
        }
        Ok(rows.first().map(|r| Known {
            publisher: r.get("publisher"),
            signed: r.get("signed"),
            version: r.get("version"),
        }))
    }

    /// Checks that the steps already applied to the tables of a plugin are the first ones of the new version, unchanged.
    async fn steps_unchanged_in(&self, conn: &mut PgConnection, id: &str, package: &Package) -> Result<()> {
        let applied: Vec<Vec<u8>> = sqlx::query_scalar(sql(format!(
            "select checksum from {} where plugin_id = $1 order by sequence",
            self.table("migration")
        )))
        .bind(id)
        .fetch_all(conn)
        .await
        .map_err(kampus_db::classify)?;
        let new = checksums(&package.manifest.migrations);
        let same = applied.len() <= new.len() && applied.iter().zip(&new).all(|(a, b)| a == b);
        if same {
            Ok(())
        } else {
            Err(Error::validation(
                "plugins.migration_changed",
                vec![FieldError::new("migrations", "unchanged")],
            ))
        }
    }
}
