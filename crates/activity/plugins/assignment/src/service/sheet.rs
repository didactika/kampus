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
// @package   kampus-activity-assignment
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------
//! The grades of an assignment in a sheet: out, one line for each person of a list, and back in, which first tells what it
//! would change and changes nothing until the grades it tells are given.

use std::collections::{BTreeSet, HashMap};

use kampus_access::Actor;
use kampus_activities::ModuleId;
use kampus_common::text::csv;
use kampus_common::{Error, FieldError, PageRequest, Result};
use kampus_files::support::names::name_of;
use kampus_module::ServiceContext;
use rust_decimal::Decimal;
use serde::Deserialize;
use uuid::Uuid;

use super::{author, rules};
use crate::module::NAME;
use crate::permissions::GRADE;
use crate::{Assignments, Change, Listing, Preview, Problem, Worker, Wrong};

/// The column with what the work is asked for by, which the sheet is read back with.
const ID: &str = "id";

/// The column with the grade, the only one that is read back.
const GRADE_COLUMN: &str = "grade";

/// How the numbers of a sheet are written, which depends on the language of the spreadsheet it is for.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Decimals {
    /// `7.5`, with commas between the columns.
    #[default]
    Point,
    /// `7,5`, with semicolons between the columns.
    Comma,
}

/// A sheet of grades.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sheet {
    /// The name of its file.
    pub name: String,
    /// The sheet, as a CSV file.
    pub text: String,
}

impl Decimals {
    /// What is between the columns.
    const fn separator(self) -> char {
        match self {
            Self::Point => ',',
            Self::Comma => ';',
        }
    }

    /// A number.
    fn written(self, number: Option<Decimal>) -> String {
        let number = number.map_or_default(|number| number.to_string());
        match self {
            Self::Point => number,
            Self::Comma => number.replace('.', ","),
        }
    }
}

/// The grade of a line, with a point or a comma; none when it is no number.
fn number(written: &str) -> Option<Decimal> {
    let number: Decimal = written.replace(',', ".").parse().ok()?;
    Some(number.round_dp(2).normalize())
}

/// What the lines of a sheet would change, one by one.
struct Reader<'w> {
    /// Everybody the sheet may be about.
    people: &'w HashMap<Uuid, Worker>,
    /// Those whose work may be graded.
    gradable: &'w BTreeSet<Uuid>,
    /// Who sends it.
    by: Uuid,
    /// The highest grade.
    max: Decimal,
    /// Those already read.
    seen: BTreeSet<Uuid>,
}

impl Reader<'_> {
    /// What a line changes; none for the grade there is.
    fn change(&mut self, id: &str, written: &str) -> std::result::Result<Option<Change>, Wrong> {
        let key: Uuid = id.parse().map_err(|_| Wrong::Unknown)?;
        let person = self
            .people
            .get(&key)
            .filter(|_| self.gradable.contains(&key))
            .ok_or(Wrong::Unknown)?;
        if !self.seen.insert(key) {
            return Err(Wrong::Repeated);
        }
        let after = number(written).ok_or(Wrong::NoNumber)?;
        if Some(after) == person.grade {
            return Ok(None);
        }
        if key == self.by {
            return Err(Wrong::OwnWork);
        }
        if after < Decimal::ZERO || after > self.max {
            return Err(Wrong::OutOfRange);
        }
        Ok(Some(Change {
            key,
            name: person.name.clone(),
            work_version: person.work_version,
            version: person.grade_version,
            before: person.grade,
            after,
        }))
    }
}

impl Assignments {
    /// The people [`Assignments::workers`] lists, all of them, in a sheet with their grades, to grade in a spreadsheet and
    /// bring it back. Needs `activity_assignment.submissions.view`.
    ///
    /// # Errors
    ///
    /// Those of [`Assignments::workers`].
    pub async fn sheet(
        &self,
        actor: &Actor,
        id: ModuleId,
        (listing, decimals): (&Listing, Decimals),
        services: &ServiceContext,
    ) -> Result<Sheet> {
        let opened = self.activities.opened(actor, id, NAME, services).await?;
        let found = self
            .listed(actor, &opened, (listing, &PageRequest::whole()), services)
            .await?;
        let max = decimals.written(rules::of(&opened.module.settings).max_grade);
        let between = decimals.separator();
        let columns = [
            ID,
            "name",
            "state",
            "handed_in_at",
            "late",
            GRADE_COLUMN,
            "max_grade",
        ];
        let mut text = format!("\u{feff}{}", csv::line_with(between, columns));
        for person in &found.items {
            let at = person.handed_in_at.map_or_default(|at| at.to_string());
            text += &csv::line_with(
                between,
                [
                    person.key.to_string().as_str(),
                    &person.name,
                    person.state.map_or("", |state| state.as_str()),
                    &at,
                    if person.late { "yes" } else { "" },
                    &decimals.written(person.grade),
                    &max,
                ],
            );
        }
        Ok(Sheet {
            name: format!("{}.csv", name_of(&opened.module.title)),
            text,
        })
    }

    /// What a sheet as that of [`Assignments::sheet`] would change, which is then given with
    /// [`Assignments::grade_several`]. Only its columns `id` and `grade` are read, wherever they are, and a line without a
    /// grade changes nothing. Needs `activity_assignment.grade`.
    ///
    /// # Errors
    ///
    /// Those of opening it, `permission_denied`, and `validation` (`activity_assignment.sheet_invalid`) for a file without
    /// those columns.
    pub async fn preview(
        &self,
        actor: &Actor,
        id: ModuleId,
        text: &str,
        services: &ServiceContext,
    ) -> Result<Preview> {
        let opened = self.activities.opened(actor, id, NAME, services).await?;
        self.access.require(actor, GRADE, opened.module.scope).await?;
        let by = author(actor)?;
        let mut lines = csv::lines(text).into_iter();
        let columns = lines.next().map_or_default(|(_, columns)| columns);
        let place = |name: &str| {
            columns
                .iter()
                .position(|column| column.trim().eq_ignore_ascii_case(name))
        };
        let (Some(key), Some(grade)) = (place(ID), place(GRADE_COLUMN)) else {
            return Err(Error::validation(
                "activity_assignment.sheet_invalid",
                vec![FieldError::new("sheet", "columns")],
            ));
        };
        let people: HashMap<Uuid, Worker> = self
            .listed(
                actor,
                &opened,
                (&Listing::default(), &PageRequest::whole()),
                services,
            )
            .await?
            .items
            .into_iter()
            .map(|person| (person.key, person))
            .collect();
        let all: Vec<Uuid> = people.keys().copied().collect();
        let gradable = self.gradable(actor, &opened, &all).await?;
        let mut reader = Reader {
            people: &people,
            gradable: &gradable,
            by: by.as_uuid(),
            max: rules::of(&opened.module.settings).max_grade.unwrap_or_default(),
            seen: BTreeSet::new(),
        };
        let mut preview = Preview {
            changes: Vec::new(),
            same: 0,
            problems: Vec::new(),
        };
        for (line, fields) in lines {
            let field = |place: usize| fields.get(place).map_or_default(|field| field.trim());
            let (id, written) = (field(key), field(grade));
            if written.is_empty() {
                preview.same += 1;
                continue;
            }
            match reader.change(id, written) {
                Ok(Some(change)) => preview.changes.push(change),
                Ok(None) => preview.same += 1,
                Err(what) => {
                    let person = id.parse().ok().and_then(|id: Uuid| people.get(&id));
                    let named = place("name").map(field).filter(|name| !name.is_empty());
                    preview.problems.push(Problem {
                        line,
                        what,
                        name: person
                            .map_or_else(|| named.unwrap_or(id).to_owned(), |person| person.name.clone()),
                        written: written.to_owned(),
                    });
                }
            }
        }
        Ok(preview)
    }
}
