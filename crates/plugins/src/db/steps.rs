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

//! The upgrade steps of the `plugins` schema: the publishers a campus trusts, the plugins it has with the version that
//! runs and the one that waits, what each was granted, and how they fail.

use kampus_db::Step;
use kampus_db::schema::{Change, Check, Column, ColumnDefault, ForeignKey, Index, OnDelete, Table, Type};

/// A foreign key whose rows go with what they refer to.
const fn of(
    columns: &'static [&'static str],
    module: Option<&'static str>,
    table: &'static str,
) -> ForeignKey {
    ForeignKey {
        columns,
        module,
        table,
        references: &["id"],
        on_delete: OnDelete::Cascade,
    }
}

/// The publishers a campus trusts, by their key.
const PUBLISHER: Table = Table {
    name: "publisher",
    columns: &[
        Column::new("id", Type::Uuid),
        Column::new("name", Type::Varchar(120)),
        Column::new("key", Type::Bytes),
        Column::new("added_at", Type::Timestamptz).default(ColumnDefault::Now),
    ],
    primary_key: &["id"],
    unique: &[&["key"]],
    ..Table::EMPTY
};

/// The plugins, also those removed, whose id and name stay their own.
const PLUGIN: Table = Table {
    name: "plugin",
    columns: &[
        Column::new("id", Type::Varchar(120)),
        Column::new("component", Type::Varchar(63)),
        Column::new("type", Type::Varchar(32)),
        Column::new("publisher", Type::Varchar(120)),
        Column::new("signed", Type::Boolean),
        Column::new("state", Type::Varchar(16)),
        Column::new("reason", Type::Varchar(16)).nullable(),
        Column::new("revision", Type::BigInt).default(ColumnDefault::Int(1)),
        Column::new("installed_at", Type::Timestamptz).nullable(),
        Column::new("changed_at", Type::Timestamptz).default(ColumnDefault::Now),
    ],
    primary_key: &["id"],
    unique: &[&["component"]],
    checks: &[
        Check::OneOf("state", &["waiting", "disabled", "enabled", "removed"]),
        Check::OneOf("reason", &["administrator", "failures"]),
    ],
    ..Table::EMPTY
};

/// The version of a plugin that runs, and the one that waits.
const VERSION: Table = Table {
    name: "version",
    columns: &[
        Column::new("id", Type::Uuid),
        Column::new("plugin_id", Type::Varchar(120)),
        Column::new("state", Type::Varchar(16)),
        Column::new("version", Type::Varchar(64)),
        Column::new("publisher", Type::Varchar(120)),
        Column::new("key", Type::Bytes).nullable(),
        Column::new("digest", Type::Bytes),
        Column::new("manifest", Type::Json("the manifest, as its crate reads it")),
        Column::new("texts", Type::Json("texts by language and key")),
        Column::new("icons", Type::Json("shapes by name")),
        Column::new("follows", Type::Varchar(64)).nullable(),
        Column::new("greeted", Type::Boolean).default(ColumnDefault::Bool(false)),
        Column::new("uploaded_at", Type::Timestamptz).default(ColumnDefault::Now),
    ],
    primary_key: &["id"],
    unique: &[&["plugin_id", "state"]],
    foreign_keys: &[of(&["plugin_id"], None, "plugin")],
    checks: &[Check::OneOf("state", &["waiting", "current"])],
    ..Table::EMPTY
};

/// The component of a version, apart so that reading versions never reads it.
const PACKAGE: Table = Table {
    name: "package",
    columns: &[
        Column::new("version_id", Type::Uuid),
        Column::new("component", Type::Bytes),
        Column::new("digest", Type::Bytes),
    ],
    primary_key: &["version_id"],
    foreign_keys: &[of(&["version_id"], None, "version")],
    without_natural_key: Some("its key is that of the version it is of"),
    ..Table::EMPTY
};

/// What a version was granted.
const GRANT: Table = Table {
    name: "grant",
    columns: &[
        Column::new("version_id", Type::Uuid),
        Column::new("capability", Type::Varchar(300)),
        Column::new("granted_at", Type::Timestamptz).default(ColumnDefault::Now),
    ],
    primary_key: &["version_id", "capability"],
    foreign_keys: &[of(&["version_id"], None, "version")],
    without_natural_key: Some("its key is the version with what it was granted"),
    ..Table::EMPTY
};

/// The steps of the tables of a plugin that were applied.
const MIGRATION: Table = Table {
    name: "migration",
    columns: &[
        Column::new("plugin_id", Type::Varchar(120)),
        Column::new("sequence", Type::Integer),
        Column::new("name", Type::Text),
        Column::new("checksum", Type::Bytes),
        Column::new("applied_at", Type::Timestamptz).default(ColumnDefault::Now),
    ],
    primary_key: &["plugin_id", "sequence"],
    foreign_keys: &[of(&["plugin_id"], None, "plugin")],
    checks: &[Check::Positive("sequence")],
    without_natural_key: Some("its key is the plugin with the number of the step"),
    ..Table::EMPTY
};

/// How plugins fail.
const FAILURE: Table = Table {
    name: "failure",
    columns: &[
        Column::new("id", Type::Uuid),
        Column::new("plugin_id", Type::Varchar(120)),
        Column::new("version", Type::Varchar(64)),
        Column::new("during", Type::Varchar(64)),
        Column::new("kind", Type::Varchar(16)),
        Column::new("detail", Type::Text),
        Column::new("at", Type::Timestamptz).default(ColumnDefault::Now),
    ],
    primary_key: &["id"],
    foreign_keys: &[of(&["plugin_id"], None, "plugin")],
    checks: &[Check::OneOf(
        "kind",
        &["broken", "computation", "memory", "time", "calls", "answer"],
    )],
    indexes: &[
        Index {
            columns: &["plugin_id", "id"],
            unique: false,
        },
        Index {
            columns: &["at"],
            unique: false,
        },
    ],
    without_natural_key: Some("a plugin may fail twice in the same way"),
    ..Table::EMPTY
};

/// The files plugins keep.
const FILE: Table = Table {
    name: "file",
    columns: &[
        Column::new("file_id", Type::Uuid),
        Column::new("plugin_id", Type::Varchar(120)),
        Column::new("scope_id", Type::Uuid),
    ],
    primary_key: &["file_id"],
    foreign_keys: &[
        of(&["file_id"], Some("files"), "file"),
        of(&["plugin_id"], None, "plugin"),
        of(&["scope_id"], Some("access"), "scope"),
    ],
    indexes: &[
        Index {
            columns: &["plugin_id", "scope_id", "file_id"],
            unique: false,
        },
        Index {
            columns: &["scope_id"],
            unique: false,
        },
    ],
    without_natural_key: Some("its key is that of the file it is of"),
    ..Table::EMPTY
};

/// The upgrade steps of this module.
pub const STEPS: &[Step] = &[Step {
    sequence: 1,
    name: "publishers, plugins, their versions, grants, tables, failures and files",
    revert: &[],
    action: None,
    changes: &[
        Change::CreateTable(PUBLISHER),
        Change::CreateTable(PLUGIN),
        Change::CreateTable(VERSION),
        Change::CreateTable(PACKAGE),
        Change::CreateTable(GRANT),
        Change::CreateTable(MIGRATION),
        Change::CreateTable(FAILURE),
        Change::CreateTable(FILE),
    ],
}];
