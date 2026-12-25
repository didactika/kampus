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

//! What may be done in a survey: answer, read what was answered, settle it, prepare the questions and keep them to be used
//! again.

use kampus_module::{PermissionDeclaration, PermissionKind, Risk, ScopeKind};

pub mod templates;

pub use templates::TEMPLATES;

/// Answers.
pub const ANSWER: &str = "activity_survey.answer";

/// Reads the results and, where they have a name, who answered what.
pub const RESPONSES_VIEW: &str = "activity_survey.responses.view";

/// Takes responses away, and reminds those who did not answer.
pub const RESPONSES_MANAGE: &str = "activity_survey.responses.manage";

/// Prepares the questions.
pub const QUESTIONS_MANAGE: &str = "activity_survey.questions.manage";

/// Keeps questions in a course, a category or a campus, and deletes those kept there.
pub const TEMPLATES_MANAGE: &str = "activity_survey.templates.manage";

/// The permissions of this plugin.
pub const PERMISSIONS: &[PermissionDeclaration] = &[
    PermissionDeclaration {
        code: ANSWER,
        kind: PermissionKind::Write,
        risks: &[],
        lowest_kind: ScopeKind::Activity,
    },
    PermissionDeclaration {
        code: RESPONSES_VIEW,
        kind: PermissionKind::Read,
        risks: &[Risk::PersonalData],
        lowest_kind: ScopeKind::Activity,
    },
    PermissionDeclaration {
        code: RESPONSES_MANAGE,
        kind: PermissionKind::Write,
        risks: &[Risk::DataLoss],
        lowest_kind: ScopeKind::Activity,
    },
    PermissionDeclaration {
        code: QUESTIONS_MANAGE,
        kind: PermissionKind::Write,
        risks: &[],
        lowest_kind: ScopeKind::Activity,
    },
    PermissionDeclaration {
        code: TEMPLATES_MANAGE,
        kind: PermissionKind::Write,
        risks: &[],
        lowest_kind: ScopeKind::Course,
    },
];
