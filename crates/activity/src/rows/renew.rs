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
// @package   kampus-activity
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! What the rows of a course module are in another one: new identifiers, and what each column named there.

use std::collections::{BTreeMap, HashMap, HashSet};

use kampus_module::Identities;
use serde_json::{Map, Value};
use uuid::Uuid;

use super::{Holds, KeptColumn, KeptRows, KeptTable};

/// Some rows, by table: each an object with its columns by name.
pub type Rows = BTreeMap<String, Vec<Map<String, Value>>>;

/// Where rows come from and where they go.
#[derive(Debug)]
pub struct Place<'p> {
    /// The course module they go with.
    pub module: Uuid,
    /// Its course.
    pub course: Uuid,
    /// Who brings them; none for the platform itself.
    pub actor: Option<Uuid>,
    /// Where they were.
    pub from: Origin<'p>,
}

/// Where rows come from.
#[derive(Debug)]
pub enum Origin<'p> {
    /// Another course module of the same campus, with its course.
    Here(Uuid, Uuid),
    /// An export, with what its identifiers are here. Each row that is brought is noted in it, for those of a later part
    /// that name it.
    Export(&'p mut Identities),
}

impl Place<'_> {
    /// What a column names in the new place, but for a row of the tables; none when it is not there.
    fn named(&self, column: &KeptColumn, old: Uuid) -> Option<Uuid> {
        let known = |kind| match &self.from {
            Origin::Export(identities) => identities.get(kind, old),
            Origin::Here(module, _) if kind == Identities::MODULE && old == *module => Some(self.module),
            Origin::Here(_, course) if kind == Identities::GROUP && *course != self.course => None,
            Origin::Here(..) => Some(old),
        };
        match column.holds {
            Holds::Course => Some(self.course),
            Holds::Known(kind) => known(kind),
            Holds::File(_) => known(Identities::FILE),
            Holds::Author => known(Identities::ACCOUNT).or(self.actor),
            Holds::Campus => matches!(self.from, Origin::Here(..)).then_some(old),
            Holds::Value | Holds::Decimal | Holds::Content(_) | Holds::Row(_) => Some(old),
        }
    }

    /// What a row of a part that was brought before is here.
    fn brought(&self, old: Uuid) -> Option<Uuid> {
        match &self.from {
            Origin::Export(identities) => identities.get(Identities::ROW, old),
            Origin::Here(..) => None,
        }
    }
}

/// The identifier a column of a row holds.
pub(super) fn identifier(row: &Map<String, Value>, column: &str) -> Option<Uuid> {
    row.get(column)?.as_str()?.parse().ok()
}

/// Gives each row an identifier of its own and what its columns name in the new place. Those that need something that
/// is not there are left out, and what a row may be without is forgotten.
#[must_use]
pub fn renew(kept: &KeptRows, mut rows: Rows, place: &mut Place<'_>) -> Rows {
    rows.retain(|name, _| kept.tables.iter().any(|t| t.name == name));
    for table in kept.tables {
        if let Some(rows) = rows.get_mut(table.name) {
            rows.retain_mut(|row| identifier(row, "id").is_some() && place_in(table, row, place));
        }
    }
    leave_out(kept, &mut rows, place);
    let mut new: HashMap<(&str, Uuid), Uuid> = HashMap::new();
    for table in kept.tables {
        for row in rows.get(table.name).into_iter().flatten() {
            if let Some(old) = identifier(row, "id") {
                new.insert((table.name, old), Uuid::now_v7());
            }
        }
    }
    for table in kept.tables {
        for row in rows.get_mut(table.name).into_iter().flatten() {
            let own = std::iter::once(("id", table.name));
            let others = table.columns.iter().filter_map(|c| match c.holds {
                Holds::Row(other) => Some((c.name, other)),
                _ => None,
            });
            for (column, of) in own.chain(others) {
                if let Some(old) = identifier(row, column) {
                    let here = new.get(&(of, old)).copied().or_else(|| place.brought(old));
                    let here = here.map_or(Value::Null, |id| id.to_string().into());
                    row.insert(column.to_owned(), here);
                }
            }
        }
    }
    if let Origin::Export(identities) = &mut place.from {
        for ((_, old), here) in new {
            identities.insert(Identities::ROW, old, here);
        }
    }
    rows
}

/// Gives a row what it names in the new place, but for other rows; says whether it has what it needs.
fn place_in(table: &KeptTable, row: &mut Map<String, Value>, place: &Place<'_>) -> bool {
    for column in table.columns {
        if matches!(
            column.holds,
            Holds::Value | Holds::Decimal | Holds::Content(_) | Holds::Row(_)
        ) {
            continue;
        }
        let Some(old) = identifier(row, column.name) else {
            continue;
        };
        let here = if column.name == table.by {
            Some(place.module)
        } else {
            place.named(column, old)
        };
        if here.is_none() && column.required {
            return false;
        }
        row.insert(
            column.name.to_owned(),
            here.map_or(Value::Null, |id| id.to_string().into()),
        );
    }
    true
}

/// Leaves out the rows that need one that is not among them, until every one has what it needs.
fn leave_out(kept: &KeptRows, rows: &mut Rows, place: &Place<'_>) {
    loop {
        let there: HashSet<(&str, Uuid)> = kept
            .tables
            .iter()
            .flat_map(|t| {
                let rows = rows.get(t.name).into_iter().flatten();
                rows.filter_map(|row| Some((t.name, identifier(row, "id")?)))
            })
            .collect();
        let mut left = false;
        for table in kept.tables {
            let Some(rows) = rows.get_mut(table.name) else {
                continue;
            };
            let before = rows.len();
            rows.retain(|row| {
                table.columns.iter().all(|column| match column.holds {
                    Holds::Row(other) if column.required || column.name == table.by => {
                        identifier(row, column.name)
                            .is_some_and(|old| there.contains(&(other, old)) || place.brought(old).is_some())
                    }
                    _ => true,
                })
            });
            left |= rows.len() < before;
        }
        if !left {
            return;
        }
    }
}
