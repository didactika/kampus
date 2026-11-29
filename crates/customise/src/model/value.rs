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
// @package   kampus-customise
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! Values of custom fields read in bulk by the modules that own the entities: what each holds, to filter, count, sort
//! and show many entities at once.

use crate::FieldId;

kampus_common::define_id! {
    /// Identifies a choice of a custom field.
    pub struct ChoiceId;
}

/// A choice of a custom field with its identity, which other modules reference.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FieldChoice {
    /// The choice.
    pub id: ChoiceId,
    /// Its field.
    pub field: FieldId,
    /// Its code, unique in its field.
    pub code: String,
    /// What it says.
    pub label: String,
}

/// The value of a custom field for one entity, as a list of many entities reads it.
#[derive(Debug, Clone, PartialEq)]
pub struct FieldValueView {
    /// The value.
    pub id: crate::FieldValueId,
    /// Its field.
    pub field: FieldId,
    /// The codes of the choices it holds, for choice fields; empty otherwise.
    pub choices: Vec<String>,
    /// What it shows: a text, a number, a date, a boolean, the label of a choice, the labels of several, or an account.
    pub display: serde_json::Value,
}
