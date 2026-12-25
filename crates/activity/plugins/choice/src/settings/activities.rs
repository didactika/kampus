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
// @package   kampus-activity-choice
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The choice as a type of activity.

use kampus_activity::rows::TookPart;
use kampus_activity::{
    ActivityKind, ActivitySetting, ActivityTypeDeclaration, CourseModuleHooks, PeopleHooks,
    SummaryDeclaration, TakingPartDeclaration, ValueKind, feature,
};

use crate::permissions::{ANSWER, ANSWERS_VIEW};
use crate::service::life::{self, KEPT};

/// Its options, each with its text and its places.
pub const OPTIONS: &str = "options";

/// Whether a person may choose several.
pub const SEVERAL: &str = "several";

/// Whether a person may change what they chose, or take it back.
pub const CHANGE: &str = "change";

/// When people see the results.
pub const RESULTS: &str = "results";

/// Whether people see who chose each option.
pub const NAMED: &str = "named";

/// Whether people see how many places are left.
pub const SHOW_LEFT: &str = "show_left";

/// The most options.
pub const MAX_OPTIONS: usize = 100;

/// Whoever chose something.
const ANSWERED: TookPart = TookPart {
    table: "answer",
    account: "account_id",
    at: "answered_at",
    only: None,
};

/// The type this plugin adds.
pub const ACTIVITY_TYPES: &[ActivityTypeDeclaration] = &[ActivityTypeDeclaration {
    code: crate::module::NAME,
    kind: ActivityKind::Activity,
    summary: "A question with options to choose from",
    icon: "how_to_vote",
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
            key: OPTIONS,
            kind: ValueKind::Rows {
                max: MAX_OPTIONS,
                fields: &[
                    ActivitySetting {
                        key: "text",
                        kind: ValueKind::Text {
                            max: 200,
                            default: "",
                        },
                    },
                    ActivitySetting {
                        key: "places",
                        kind: ValueKind::Integer {
                            min: 0,
                            max: 100_000,
                            default: 0,
                        },
                    },
                ],
            },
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
            key: SHOW_LEFT,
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
            kind: ValueKind::Choice {
                options: &["never", "after_answering", "after_closing", "always"],
                default: "after_answering",
            },
        },
        ActivitySetting {
            key: NAMED,
            kind: ValueKind::Boolean { default: false },
        },
    ],
    hooks: CourseModuleHooks {
        created: Some(life::created),
        updated: Some(life::updated),
        copied: Some(|copy| life::created(copy.copy)),
        reset: Some(|reset| KEPT.reset(reset)),
        export: Some(|export| KEPT.export(export)),
        import: Some(|import| life::created(import.into)),
        people: Some(PeopleHooks {
            export: |export| KEPT.export_people(export),
            import: |import| KEPT.import_people(import),
        }),
        ..CourseModuleHooks::NONE
    },
    summarise: Some(SummaryDeclaration {
        review: ANSWERS_VIEW,
        read: crate::service::summary::read,
    }),
    taking_part: Some(TakingPartDeclaration {
        review: ANSWERS_VIEW,
        take_part: ANSWER,
        read: |ask| Box::pin(KEPT.took_part(&ANSWERED, ask)),
    }),
    ..ActivityTypeDeclaration::EMPTY
}];
