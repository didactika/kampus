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

//! What the assignment tells people when something happens: to whoever grades, that work was handed in; to its author,
//! that it was given back, that something was said of it, or that their dates are others.

use kampus_activities::Target;
use kampus_common::Error;
use kampus_module::{EventRun, JobFuture, ListenerDeclaration};
use serde::de::DeserializeOwned;

use crate::events::{COMMENTED, HANDED_IN, RETURNED};
use crate::{Assignments, module};

/// The listeners of this plugin.
pub const LISTENERS: &[ListenerDeclaration] = &[
    ListenerDeclaration {
        event: HANDED_IN,
        name: "tell_who_grades",
        run: tell_who_grades,
    },
    ListenerDeclaration {
        event: RETURNED,
        name: "tell_returned",
        run: tell_author,
    },
    ListenerDeclaration {
        event: COMMENTED,
        name: "tell_commented",
        run: tell_author,
    },
    ListenerDeclaration {
        event: kampus_activities::events::EXCEPTION_CHANGED,
        name: "tell_dates_given",
        run: tell_dates,
    },
];

/// Something the payload of an event names.
fn field<T: DeserializeOwned>(run: &EventRun<'_>, name: &str) -> Result<T, Error> {
    serde_json::from_value(run.event.payload[name].clone())
        .map_err(|_| Error::validation("activity_assignment.event_invalid", Vec::new()))
}

/// Tells whoever grades somebody that their work arrived.
fn tell_who_grades(run: EventRun<'_>) -> JobFuture<'_> {
    Box::pin(async move {
        let (id, account) = (field(&run, "module")?, field(&run, "account")?);
        run.services
            .service::<Assignments>()?
            .tell_who_grades((id, account), &run.event.id.to_string(), run.services)
            .await
            .map(drop)
    })
}

/// Tells the author of a piece of work what happened to it.
fn tell_author(run: EventRun<'_>) -> JobFuture<'_> {
    Box::pin(async move {
        let (id, account) = (field(&run, "module")?, field(&run, "account")?);
        run.services
            .service::<Assignments>()?
            .tell_author(
                run.event.code.as_str(),
                (id, account),
                &run.event.id.to_string(),
                run.services,
            )
            .await
            .map(drop)
    })
}

/// Tells a person, or the people of a group, that their dates in an assignment are others.
fn tell_dates(run: EventRun<'_>) -> JobFuture<'_> {
    Box::pin(async move {
        if run.event.payload["type"] != module::NAME {
            return Ok(());
        }
        let person: Option<_> = field(&run, "account")?;
        let target = match person {
            Some(person) => Target::Person(person),
            None => Target::Group(field(&run, "group")?),
        };
        run.services
            .service::<Assignments>()?
            .tell_dates(field(&run, "module")?, target, run.services)
            .await
            .map(drop)
    })
}
