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
// @package   kampus-server
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The modules of this build, in dependency order, written by `tools/repo-check --fix` from
//! the module crates. Do not edit by hand.

/// Every module of this build.
pub const MODULES: &[&kampus_module::Module] = &[
    &kampus_events::MODULE,
    &kampus_tasks::MODULE,
    &kampus_access::MODULE,
    &kampus_settings::MODULE,
    &kampus_identity::MODULE,
    &kampus_files::MODULE,
    &kampus_customise::MODULE,
    &kampus_users::MODULE,
    &kampus_courses::MODULE,
    &kampus_enrol::MODULE,
    &kampus_activities::MODULE,
    &kampus_questions::MODULE,
    &kampus_records::MODULE,
    &kampus_progress::MODULE,
    &kampus_notify::MODULE,
    &kampus_calendar::MODULE,
    &kampus_reports::MODULE,
    &kampus_privacy::MODULE,
    &kampus_plugins::MODULE,
    &kampus_activity_assignment::MODULE,
    &kampus_activity_choice::MODULE,
    &kampus_activity_folder::MODULE,
    &kampus_activity_forum::MODULE,
    &kampus_activity_label::MODULE,
    &kampus_activity_link::MODULE,
    &kampus_activity_survey::MODULE,
    &kampus_outline_sections::MODULE,
    &kampus_question_description::MODULE,
    &kampus_question_matching::MODULE,
    &kampus_question_multiple_choice::MODULE,
    &kampus_question_numerical::MODULE,
    &kampus_question_short_answer::MODULE,
    &kampus_question_true_false::MODULE,
    &kampus_widget_catalogue::MODULE,
    &kampus_widget_course_content::MODULE,
    &kampus_widget_course_grades::MODULE,
    &kampus_widget_course_progress::MODULE,
    &kampus_widget_course_summary::MODULE,
    &kampus_widget_my_courses::MODULE,
    &kampus_widget_notifications::MODULE,
    &kampus_widget_online::MODULE,
    &kampus_widget_text::MODULE,
    &kampus_widget_unfinished::MODULE,
    &kampus_widget_upcoming::MODULE,
    &kampus_widget_welcome::MODULE,
];

/// The plugin types with a crate of their own.
pub const TYPES: &[&str] = &[
    kampus_activity::TYPE,
    kampus_local::TYPE,
    kampus_outline::TYPE,
    kampus_question::TYPE,
    kampus_widget::TYPE,
];

/// The packages of the modules that come from outside the repository.
pub const EXTERNAL: &[&str] = &[];
