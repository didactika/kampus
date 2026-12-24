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
// @package   kampus-activities
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The words of activities a campus may rename.

use kampus_module::{Gender, TermDeclaration, TermForms};

/// The words of this module.
pub const TERMS: &[TermDeclaration] = &[
    TermDeclaration {
        code: "activities.activity",
        forms: &[
            TermForms {
                language: "en",
                singular: "activity",
                plural: "activities",
                gender: None,
            },
            TermForms {
                language: "es",
                singular: "actividad",
                plural: "actividades",
                gender: Some(Gender::Feminine),
            },
        ],
    },
    TermDeclaration {
        code: "activities.material",
        forms: &[
            TermForms {
                language: "en",
                singular: "material",
                plural: "materials",
                gender: None,
            },
            TermForms {
                language: "es",
                singular: "material",
                plural: "materiales",
                gender: Some(Gender::Masculine),
            },
        ],
    },
];
