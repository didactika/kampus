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
// @package   kampus-questions
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The question bank of Kampus: the questions of a course, or of a category for the courses in it, in folders and with
//! their versions. A question that is ready never changes: saving it again makes another version, so whoever was asked an
//! earlier one is graded and shown what they were asked. What each type of question keeps and how it is graded belongs to
//! its plugin (`kampus-question`).

pub mod db;
pub mod http;
pub mod model;
pub mod module;
pub mod permissions;
pub mod privacy;
pub mod service;
pub mod settings;

use kampus_access::Access;
use kampus_common::Result;
use kampus_courses::Courses;
use kampus_db::Database;
use kampus_files::Files;
use kampus_module::question::QuestionTypeDeclaration;
use kampus_module::{Modules, ServiceContext};

pub use model::{
    Bank, Copied, Deleted, Folder, FolderFields, Listed, NewQuestion, Place, Question, QuestionFields,
    QuestionFilter, QuestionId, Standing, State, Trial, Tried, TypeOffered, VersionInfo,
};
pub use module::MODULE;

/// The question banks of an installation.
#[derive(Debug, Clone)]
pub struct Questions {
    /// The database of the installation.
    db: Database,
    /// Access, for who writes and who reads a bank.
    access: Access,
    /// Courses, for the names of the places that have one.
    courses: Courses,
    /// Files, for those of the texts.
    files: Files,
    /// The modules of the campus, which declare the types of question.
    modules: Modules,
}

impl Questions {
    /// The question banks of a build, from the services of the modules before this one.
    ///
    /// # Errors
    ///
    /// `internal` (`module.service_missing`) without one of them.
    pub fn new(services: &ServiceContext) -> Result<Self> {
        Ok(Self {
            db: services.service()?,
            access: services.service()?,
            courses: services.service()?,
            files: services.service()?,
            modules: services.service()?,
        })
    }

    /// The type of question of a code, among those the campus has.
    #[must_use]
    pub fn declared(&self, code: &str) -> Option<&'static QuestionTypeDeclaration> {
        self.types().find(|q| q.code == code)
    }

    /// The types of question of the campus: those somebody answers, and then the others.
    fn types(&self) -> impl Iterator<Item = &'static QuestionTypeDeclaration> {
        let every = self.modules.iter().flat_map(|m| m.question_types.iter());
        let (asked, read): (Vec<_>, Vec<_>) = every.partition(|q| q.asks);
        asked.into_iter().chain(read)
    }

    /// The quoted name of a table of this module.
    fn table(&self, name: &str) -> String {
        format!("{}.\"{name}\"", self.db.prefix().schema(module::NAME))
    }
}

/// Adds the service of this module to those of the build.
fn services(context: ServiceContext) -> Result<ServiceContext> {
    let questions = Questions::new(&context)?;
    Ok(context.with(questions))
}

/// Wraps SQL built by this module as audited: only quoted, prefixed table names are interpolated, and every value is
/// bound.
fn sql(text: String) -> sqlx::AssertSqlSafe<String> {
    sqlx::AssertSqlSafe(text)
}
