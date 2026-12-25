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

//! Reading reports: those somebody may read in a place, and one of them a page at a time, with their rights at that
//! moment.

use std::collections::BTreeMap;

use kampus_access::{Actor, ScopeId};
use kampus_common::{Error, FieldError, PageRequest, Result};
use kampus_customise::settings::customise::time_zone;
use kampus_module::{
    ReportAsk, ReportChoices, ReportDeclaration, ReportFilter, ReportPage, ReportPlace, ServiceContext,
};

use kampus_notify::permissions::MESSAGE_MANY;

use super::place::Place;
use crate::permissions::EXPORT;
use crate::{Offered, Report, Reports};

/// The longest search, in characters.
const SEARCH: usize = 100;

/// A report as it is told to whoever may read it.
fn told(declared: &ReportDeclaration) -> Report {
    Report {
        code: declared.code,
        text: declared.text(),
        icon: declared.icon,
        place: declared.place,
        filters: declared.filters.to_vec(),
        columns: declared.columns.to_vec(),
        writes_to: declared.writes_to,
    }
}

/// A choice that is not as the report takes it.
fn wrong(field: &'static str, reason: &'static str) -> Error {
    Error::validation("reports.choice_invalid", vec![FieldError::new(field, reason)])
}

/// The choices somebody made, checked against what a report may be narrowed by and with what it takes when nobody says.
pub(crate) fn checked(declared: &ReportDeclaration, made: &ReportChoices) -> Result<ReportChoices> {
    let mut choices = ReportChoices::default();
    for filter in declared.filters {
        match *filter {
            ReportFilter::Search => {
                let words = made.search.as_deref().map_or_default(str::trim);
                if words.chars().count() > SEARCH {
                    return Err(wrong("search", "too_long"));
                }
                choices.search = (!words.is_empty()).then(|| words.to_owned());
            }
            ReportFilter::Period => {
                if made.from.zip(made.to).is_some_and(|(from, to)| from > to) {
                    return Err(wrong("to", "order"));
                }
                (choices.from, choices.to) = (made.from, made.to);
            }
            ReportFilter::Days { min, max, default } => {
                let days = made.days.unwrap_or(default);
                if !(min..=max).contains(&days) {
                    return Err(wrong("days", "range"));
                }
                choices.days = Some(days);
            }
            ReportFilter::Group => choices.group = made.group,
            ReportFilter::Activity { required } => {
                if required && made.activity.is_none() {
                    return Err(wrong("activity", "required"));
                }
                choices.activity = made.activity;
            }
            ReportFilter::Show { values } => {
                if made.show.as_deref().is_some_and(|show| !values.contains(&show)) {
                    return Err(wrong("show", "one_of"));
                }
                choices.show.clone_from(&made.show);
            }
        }
    }
    let unknown = [
        (
            "search",
            made.search.is_some() && !has(declared, |f| matches!(f, ReportFilter::Search)),
        ),
        (
            "from",
            made.from.is_some() && !has(declared, |f| matches!(f, ReportFilter::Period)),
        ),
        (
            "to",
            made.to.is_some() && !has(declared, |f| matches!(f, ReportFilter::Period)),
        ),
        (
            "days",
            made.days.is_some() && !has(declared, |f| matches!(f, ReportFilter::Days { .. })),
        ),
        (
            "group",
            made.group.is_some() && !has(declared, |f| matches!(f, ReportFilter::Group)),
        ),
        (
            "activity",
            made.activity.is_some() && !has(declared, |f| matches!(f, ReportFilter::Activity { .. })),
        ),
        (
            "show",
            made.show.is_some() && !has(declared, |f| matches!(f, ReportFilter::Show { .. })),
        ),
    ];
    match unknown.iter().find(|(_, there)| *there) {
        Some((field, _)) => Err(wrong(field, "unknown")),
        None => Ok(choices),
    }
}

/// Whether a report may be narrowed by something.
fn has(declared: &ReportDeclaration, which: impl Fn(&ReportFilter) -> bool) -> bool {
    declared.filters.iter().any(which)
}

impl Reports {
    /// A report of a kind of place, by its code.
    ///
    /// # Errors
    ///
    /// `not_found` (`reports.report_unknown`) when no module offers it there.
    pub(crate) fn declared(&self, code: &str, place: ReportPlace) -> Result<&'static ReportDeclaration> {
        self.modules
            .iter()
            .flat_map(|module| module.reports)
            .find(|report| report.code == code && report.place == place)
            .ok_or_else(|| Error::not_found("reports.report_unknown"))
    }

    /// The reports the actor may read in a campus or a course, and whether they may take them to a file.
    ///
    /// # Errors
    ///
    /// `not_found` for a scope that is neither and for a course they do not enter, `permission_denied` when they may read
    /// none there.
    pub async fn offered(&self, actor: &Actor, scope: ScopeId) -> Result<Offered> {
        let place = self.place(scope).await?;
        if place.course.is_some() && !self.courses.enters(actor, scope).await? {
            return Err(Error::not_found("courses.course_not_found"));
        }
        let mut allowed: BTreeMap<&'static str, bool> = BTreeMap::new();
        let mut reports = Vec::new();
        for declared in self.modules.iter().flat_map(|module| module.reports) {
            if declared.place != place.kind() {
                continue;
            }
            let may = if let Some(may) = allowed.get(declared.permission) {
                *may
            } else {
                let may = self
                    .access
                    .check(actor, declared.permission, scope)
                    .await?
                    .allowed;
                allowed.insert(declared.permission, may);
                may
            };
            if may {
                reports.push(told(declared));
            }
        }
        if reports.is_empty() {
            return Err(Error::permission_denied("access.denied"));
        }
        let exports = self.access.check(actor, EXPORT, scope).await?.allowed;
        let writes = reports.iter().any(|report| report.writes_to)
            && self.access.check(actor, MESSAGE_MANY, scope).await?.allowed;
        Ok(Offered {
            reports,
            exports,
            writes,
        })
    }

    /// A page of a report, as the actor may read it now.
    ///
    /// # Errors
    ///
    /// `not_found` for a scope or a report there is not, `permission_denied` without its permission, `validation`
    /// (`reports.choice_invalid`) for a choice it does not take.
    pub async fn read(
        &self,
        actor: &Actor,
        (scope, code): (ScopeId, &str),
        choices: &ReportChoices,
        page: &PageRequest,
        services: &ServiceContext,
    ) -> Result<ReportPage> {
        let place = self.place(scope).await?;
        let declared = self.declared(code, place.kind())?;
        let choices = checked(declared, choices)?;
        self.read_in(actor, (&place, declared), &choices, page, services)
            .await
    }

    /// A page of a report whose place and choices are checked already.
    pub(crate) async fn read_in(
        &self,
        actor: &Actor,
        (place, declared): (&Place, &ReportDeclaration),
        choices: &ReportChoices,
        page: &PageRequest,
        services: &ServiceContext,
    ) -> Result<ReportPage> {
        let (reader, viewing) = match actor {
            Actor::Principal(person) => (person.as_uuid(), None),
            Actor::ViewAs(person, view) => (person.as_uuid(), Some(view.as_uuid())),
            Actor::Visitor(_) => return Err(Error::permission_denied("access.denied")),
        };
        let people = self
            .told_of(actor, declared.permission, place, choices.group)
            .await?;
        let zone = time_zone(&self.settings, place.campus).await?;
        let read = (declared.read)(ReportAsk {
            campus: place.campus.as_uuid(),
            scope: place.scope.as_uuid(),
            course: place.course.map(|course| course.as_uuid()),
            reader,
            viewing,
            people: people.as_deref(),
            choices,
            time_zone: &zone,
            page,
            services,
        })
        .await?;
        if read.rows.iter().any(|row| row.len() != declared.columns.len()) {
            return Err(Error::internal("reports.row_invalid").with_param("report", declared.code));
        }
        Ok(read)
    }
}
