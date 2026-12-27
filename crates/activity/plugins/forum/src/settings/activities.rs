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
// @package   kampus-activity-forum
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The forum as a type of activity.

use kampus_activity::{
    ActivityKind, ActivitySetting, ActivityTypeDeclaration, CourseModuleHooks, PeopleHooks,
    SummaryDeclaration, TakingPartDeclaration, ValueKind, feature,
};

use super::files::MAX_MEGABYTES;
use crate::permissions::{ANSWER, LEAD};
use crate::service::life::{self, KEPT};

/// Who starts discussions and who reads what.
pub const KIND: &str = "kind";

/// Whether each person starts one discussion at most.
pub const ONE_EACH: &str = "one_each";

/// Whether announcements are answered.
pub const ANSWERED_ANNOUNCEMENTS: &str = "answered_announcements";

/// How much of it people are told of without choosing.
pub const FOLLOWING: &str = "following";

/// How many files a message takes.
pub const MAX_FILES: &str = "max_files";

/// The size of the largest file, in megabytes.
pub const MAX_FILE_MB: &str = "max_file_mb";

/// After how many days without messages a discussion closes by itself; never with 0.
pub const IDLE_DAYS: &str = "idle_days";

/// How many messages each person may write in [`LIMIT_HOURS`]; as many as they want with 0.
pub const LIMIT_MESSAGES: &str = "limit_messages";

/// In how many hours the messages of a person are counted.
pub const LIMIT_HOURS: &str = "limit_hours";

/// A whole number of a setting.
const fn whole(key: &'static str, (min, max): (i64, i64), default: i64) -> ActivitySetting {
    ActivitySetting {
        key,
        kind: ValueKind::Integer { min, max, default },
    }
}

/// A setting that is on or off, off at first.
const fn off(key: &'static str) -> ActivitySetting {
    ActivitySetting {
        key,
        kind: ValueKind::Boolean { default: false },
    }
}

/// The type this plugin adds.
pub const ACTIVITY_TYPES: &[ActivityTypeDeclaration] = &[ActivityTypeDeclaration {
    code: crate::module::NAME,
    kind: ActivityKind::Activity,
    summary: "Discussions, announcements, or questions everybody answers",
    icon: "forum",
    features: &[
        feature::COPY,
        feature::EXCEPTIONS,
        feature::SUBMISSIONS,
        feature::GROUPS,
    ],
    settings: &[
        ActivitySetting {
            key: "about",
            kind: ValueKind::Content { max: 100_000 },
        },
        ActivitySetting {
            key: KIND,
            kind: ValueKind::Choice {
                options: &["discussions", "announcements", "single", "questions"],
                default: "discussions",
            },
        },
        ActivitySetting {
            key: "closes_at",
            kind: ValueKind::Instant,
        },
        ActivitySetting {
            key: FOLLOWING,
            kind: ValueKind::Choice {
                options: &["usual", "mine", "started", "everything", "always"],
                default: "usual",
            },
        },
        off(ONE_EACH),
        off(ANSWERED_ANNOUNCEMENTS),
        whole(MAX_FILES, (0, 20), 5),
        whole(MAX_FILE_MB, (1, MAX_MEGABYTES), 50),
        whole(IDLE_DAYS, (0, 365), 0),
        whole(LIMIT_MESSAGES, (0, 1_000), 0),
        whole(LIMIT_HOURS, (1, 720), 24),
    ],
    more: &[
        FOLLOWING,
        ONE_EACH,
        ANSWERED_ANNOUNCEMENTS,
        MAX_FILES,
        MAX_FILE_MB,
        IDLE_DAYS,
        LIMIT_MESSAGES,
        LIMIT_HOURS,
    ],
    hooks: CourseModuleHooks {
        updated: Some(life::updated),
        reset: Some(|reset| KEPT.reset(reset)),
        export: Some(|export| KEPT.export(export)),
        import: Some(|import| KEPT.import(import)),
        people: Some(PeopleHooks {
            export: |export| KEPT.export_people(export),
            import: |import| KEPT.import_people(import),
        }),
        ..CourseModuleHooks::NONE
    },
    summarise: Some(SummaryDeclaration {
        review: LEAD,
        read: crate::service::summary::read,
    }),
    taking_part: Some(TakingPartDeclaration {
        review: LEAD,
        take_part: ANSWER,
        read: crate::service::summary::took_part,
    }),
    ..ActivityTypeDeclaration::EMPTY
}];
