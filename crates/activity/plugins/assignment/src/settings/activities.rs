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

//! The assignment as a type of activity.

use kampus_activity::rows::TookPart;
use kampus_activity::{
    ActivityKind, ActivitySetting, ActivityTypeDeclaration, CourseModuleHooks, GradeItemDeclaration,
    PeopleHooks, SummaryDeclaration, TakingPartDeclaration, ValueKind, feature,
};

use super::files::MAX_MEGABYTES;
use crate::permissions::{SUBMISSIONS_VIEW, SUBMIT};
use crate::service::life::{self, KEPT};

/// What people hand in: files, a text or both.
pub const HAND_IN: &str = "hand_in";

/// How many files at most.
pub const MAX_FILES: &str = "max_files";

/// The size of the largest file, in megabytes.
pub const MAX_FILE_MB: &str = "max_file_mb";

/// The kinds of files, by the end of their names; any without them.
pub const FILE_KINDS: &str = "file_kinds";

/// How many words at most; any without it.
pub const MAX_WORDS: &str = "max_words";

/// Whether what is saved waits until its author hands it in.
pub const DRAFTS: &str = "drafts";

/// Whether people declare that the work is their own.
pub const DECLARATION: &str = "declaration";

/// What they accept, instead of the text of the campus.
pub const DECLARATION_TEXT: &str = "declaration_text";

/// The highest grade; it is not graded with 0.
pub const MAX_GRADE: &str = "max_grade";

/// The grade that passes; none with 0.
pub const PASS_GRADE: &str = "pass_grade";

/// The highest grade there may be.
const GRADE_LIMIT: i64 = 1_000;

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

/// A date of a setting.
const fn date(key: &'static str) -> ActivitySetting {
    ActivitySetting {
        key,
        kind: ValueKind::Instant,
    }
}

/// The work that was handed in, and not the one that is still a draft or was given back.
const HANDED_IN: TookPart = TookPart {
    table: "submission",
    account: "account_id",
    at: "handed_in_at",
    only: Some(("state", "submitted")),
};

/// The type this plugin adds.
pub const ACTIVITY_TYPES: &[ActivityTypeDeclaration] = &[ActivityTypeDeclaration {
    code: crate::module::NAME,
    kind: ActivityKind::Activity,
    summary: "Work people hand in, to be read and graded",
    icon: "assignment",
    features: &[
        feature::COPY,
        feature::EXCEPTIONS,
        feature::SUBMISSIONS,
        feature::GRADING,
        feature::GROUPS,
    ],
    settings: &[
        ActivitySetting {
            key: "about",
            kind: ValueKind::Content { max: 100_000 },
        },
        date("opens_at"),
        date("due_at"),
        date("cutoff_at"),
        ActivitySetting {
            key: HAND_IN,
            kind: ValueKind::Choice {
                options: &["files", "text", "both"],
                default: "files",
            },
        },
        whole(MAX_FILES, (1, 50), 5),
        whole(MAX_FILE_MB, (1, MAX_MEGABYTES), 50),
        ActivitySetting {
            key: FILE_KINDS,
            kind: ValueKind::Text {
                max: 200,
                default: "",
            },
        },
        whole(MAX_WORDS, (0, 100_000), 0),
        off(DRAFTS),
        off(DECLARATION),
        ActivitySetting {
            key: DECLARATION_TEXT,
            kind: ValueKind::Text {
                max: 2_000,
                default: "",
            },
        },
        ActivitySetting {
            key: MAX_GRADE,
            kind: ValueKind::Decimal {
                min: 0,
                max: GRADE_LIMIT,
                default: 100,
            },
        },
        ActivitySetting {
            key: PASS_GRADE,
            kind: ValueKind::Decimal {
                min: 0,
                max: GRADE_LIMIT,
                default: 0,
            },
        },
    ],
    more: &[
        MAX_FILE_MB,
        FILE_KINDS,
        MAX_WORDS,
        DRAFTS,
        DECLARATION,
        DECLARATION_TEXT,
        PASS_GRADE,
    ],
    grades: &[GradeItemDeclaration {
        number: 0,
        name: None,
        max: MAX_GRADE,
        pass: Some(PASS_GRADE),
    }],
    hooks: CourseModuleHooks {
        created: Some(life::checked),
        updated: Some(life::checked),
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
        review: SUBMISSIONS_VIEW,
        read: crate::service::summary::read,
    }),
    taking_part: Some(TakingPartDeclaration {
        review: SUBMISSIONS_VIEW,
        take_part: SUBMIT,
        read: |ask| Box::pin(KEPT.took_part(&HANDED_IN, ask)),
    }),
    ..ActivityTypeDeclaration::EMPTY
}];
