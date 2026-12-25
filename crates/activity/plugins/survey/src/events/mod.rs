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

//! The events of the survey: somebody answered, a response was taken away, or its questions changed. None says what was
//! answered, and none joins a person with a response.

use kampus_module::EventDeclaration;

/// Somebody answered, or changed what they had answered.
pub const ANSWERED: &str = "activity_survey.answered";

/// A response was taken away.
pub const RESPONSE_DELETED: &str = "activity_survey.response_deleted";

/// The questions changed.
pub const QUESTIONS_CHANGED: &str = "activity_survey.questions_changed";

/// Those who did not answer were reminded.
pub const REMINDED: &str = "activity_survey.reminded";

/// The events of this plugin.
pub const EVENTS: &[EventDeclaration] = &[
    EventDeclaration {
        code: ANSWERED,
        version: 1,
        summary: "Somebody answered a survey, or changed what they had answered",
        fields: &["module", "course", "account"],
        audited: false,
        personal_fields: &["account"],
    },
    EventDeclaration {
        code: RESPONSE_DELETED,
        version: 1,
        summary: "A response of a survey was taken away",
        fields: &["module", "course", "response"],
        audited: true,
        personal_fields: &[],
    },
    EventDeclaration {
        code: QUESTIONS_CHANGED,
        version: 1,
        summary: "The questions of a survey changed",
        fields: &["module", "course", "version"],
        audited: false,
        personal_fields: &[],
    },
    EventDeclaration {
        code: REMINDED,
        version: 1,
        summary: "Those who had not answered a survey were reminded",
        fields: &["module", "course"],
        audited: true,
        personal_fields: &[],
    },
];
