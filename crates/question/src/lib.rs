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
// @package   kampus-question
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
//! The question type: what the question bank holds and a quiz asks. A plugin declares one type of question by its
//! [`kind::QuestionKind`]: what a question of it keeps, which parts it has, its right answer and how an answer is graded.
//! What surrounds it belongs to the core: versions, files, the mixing of the choices and what a learner may know, which is
//! decided in [`play`] for every type. The plugins live in `plugins/<name>`, with the editor of their questions in `web/`.

pub mod conformance;
pub mod declaration;
pub mod kind;
pub mod marks;
pub mod play;

pub use declaration::*;
pub use kind::{QuestionKind, declare};

/// The name of the type, the prefix of every plugin of it: `question_<name>`, package `kampus-question-<name>`.
pub const TYPE: &str = "question";
