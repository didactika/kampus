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
// @package   kampus-sdk
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! What a plugin asks the campus in every call: who it works for, its settings, its texts and its log.

use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::bindings::widget::kampus::plugin::{context, permissions, settings, strings};
use crate::problem::{Problem, ProblemKind, Result};

pub use context::Caller;

/// Who the plugin works for in this call, and when.
#[must_use]
pub fn caller() -> Caller {
    context::current()
}

/// The account signed in.
///
/// # Errors
///
/// `denied` for a visitor, and in a job or an event.
pub fn signed_in() -> Result<String> {
    caller()
        .account
        .ok_or_else(|| Problem::denied("account.required"))
}

/// The scope the call is about: a campus, a course, an activity.
///
/// # Errors
///
/// `not_found` in a job or an event, which are about none.
pub fn scope() -> Result<String> {
    caller()
        .scope
        .ok_or_else(|| Problem::not_found("scope.required"))
}

/// A new identifier, ordered by time.
#[must_use]
pub fn new_id() -> String {
    context::new_id()
}

/// Whether whoever the plugin works for holds a permission in the scope of the call: one of the plugin, written whole
/// (`local_register.view`), or one of the campus.
#[must_use]
pub fn may(permission: &str) -> bool {
    caller()
        .scope
        .is_some_and(|scope| permissions::check(permission, &scope).unwrap_or(false))
}

/// The value of a setting of the plugin, by its name in the manifest, as it applies in the scope of the call.
///
/// # Errors
///
/// `not_found` when the manifest declares none with that name, and `internal` when it is of another kind.
pub fn setting<T: DeserializeOwned>(name: &str) -> Result<T> {
    typed(serde_json::from_str(&settings::get(name)?).ok())
}

/// A value of the campus as the plugin expects it.
pub(crate) fn typed<T: DeserializeOwned>(value: Option<Value>) -> Result<T> {
    value
        .and_then(|value| serde_json::from_value(value).ok())
        .ok_or_else(|| Problem::new(ProblemKind::Internal, "setting.unexpected"))
}

/// A text of `strings/` in the language of the call, by its key without the name of the plugin.
#[must_use]
pub fn text(key: &str) -> String {
    strings::text(key, &[])
}

/// A text with its values: `text_with("left", &[("count", &left)])` puts one in `{count}`.
#[must_use]
pub fn text_with(key: &str, values: &[(&str, &dyn std::fmt::Display)]) -> String {
    let values: Vec<(String, String)> = values
        .iter()
        .map(|(name, value)| ((*name).to_owned(), value.to_string()))
        .collect();
    strings::text(key, &values)
}

/// A word of the campus, such as `courses.course`, as the scope of the call names it.
#[must_use]
pub fn term(code: &str) -> String {
    strings::term(code, false)
}

/// The same word for several.
#[must_use]
pub fn terms(code: &str) -> String {
    strings::term(code, true)
}

/// The log of the campus. Nothing personal is written in it.
pub mod log {
    use crate::bindings::widget::kampus::plugin::log::{Level, write};

    /// Writes something only its maker looks for.
    pub fn debug(message: &str) {
        write(Level::Debug, message, &[]);
    }

    /// Writes something to know.
    pub fn info(message: &str) {
        write(Level::Info, message, &[]);
    }

    /// Writes something to look at.
    pub fn warn(message: &str) {
        write(Level::Warn, message, &[]);
    }

    /// Writes something that went wrong.
    pub fn error(message: &str) {
        write(Level::Error, message, &[]);
    }
}
