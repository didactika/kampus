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
// @package   kampus-activity-survey
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The survey as a type of activity.

use kampus_activity::{
    ActivityKind, ActivitySetting, ActivityTypeDeclaration, CourseModuleHooks, PeopleHooks,
    SummaryDeclaration, TakingPartDeclaration, ValueKind, feature,
};

use crate::permissions::{ANSWER, RESPONSES_VIEW};
use crate::service::life::{self, KEPT};

/// Whether nobody can tell who answered what.
pub const ANONYMOUS: &str = "anonymous";

/// Whether a person may answer several times.
pub const SEVERAL: &str = "several";

/// Whether a person may change what they answered.
pub const CHANGE: &str = "change";

/// Whether whoever answered sees what the answers add up to.
pub const RESULTS: &str = "results";

/// The type this plugin adds.
pub const ACTIVITY_TYPES: &[ActivityTypeDeclaration] = &[ActivityTypeDeclaration {
    code: crate::module::NAME,
    kind: ActivityKind::Activity,
    summary: "Questions to a group of people, with a name or without one",
    icon: "assignment_turned_in",
    features: &[
        feature::COPY,
        feature::EXCEPTIONS,
        feature::SUBMISSIONS,
        feature::GROUPS,
    ],
    settings: &[
        ActivitySetting {
            key: "about",
            kind: ValueKind::Content { max: 20_000 },
        },
        ActivitySetting {
            key: ANONYMOUS,
            kind: ValueKind::Boolean { default: true },
        },
        ActivitySetting {
            key: SEVERAL,
            kind: ValueKind::Boolean { default: false },
        },
        ActivitySetting {
            key: CHANGE,
            kind: ValueKind::Boolean { default: true },
        },
        ActivitySetting {
            key: "opens_at",
            kind: ValueKind::Instant,
        },
        ActivitySetting {
            key: "closes_at",
            kind: ValueKind::Instant,
        },
        ActivitySetting {
            key: RESULTS,
            kind: ValueKind::Boolean { default: false },
        },
        ActivitySetting {
            key: "thanks",
            kind: ValueKind::Content { max: 20_000 },
        },
    ],
    hooks: CourseModuleHooks {
        created: Some(|change| KEPT.created(change)),
        updated: Some(life::updated),
        copied: Some(|copy| KEPT.copied(copy)),
        reset: Some(life::reset),
        export: Some(|export| KEPT.export(export)),
        import: Some(|import| KEPT.import(import)),
        people: Some(PeopleHooks {
            export: |export| KEPT.export_people(export),
            import: life::import_people,
        }),
        ..CourseModuleHooks::NONE
    },
    summarise: Some(SummaryDeclaration {
        review: RESPONSES_VIEW,
        read: crate::service::summary::read,
    }),
    taking_part: Some(TakingPartDeclaration {
        review: RESPONSES_VIEW,
        take_part: ANSWER,
        read: life::took_part,
    }),
    ..ActivityTypeDeclaration::EMPTY
}];
