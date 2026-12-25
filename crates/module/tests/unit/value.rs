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
// @package   kampus-module
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The kinds of value a setting declares, and which values they take.

use kampus_module::ValueKind;
use serde_json::json;

#[test]
fn a_time_zone_is_the_name_of_one_that_exists() {
    let kind = ValueKind::TimeZone { default: "UTC" };
    assert_eq!(kind.default_value(), json!("UTC"));
    let stored = kind.stored();
    assert_eq!(stored, json!({ "type": "time_zone" }));
    for zone in ["UTC", "Atlantic/Canary", "America/Bogota"] {
        assert!(kind.accepts(&json!(zone)), "{zone}");
        assert!(ValueKind::stored_accepts(&stored, &json!(zone)), "{zone}");
    }
    for value in [
        json!(""),
        json!("Atlantic/Nowhere"),
        json!("Etc/Unknown"),
        json!("+01:00"),
        json!(1),
        json!(null),
    ] {
        assert!(!kind.accepts(&value), "{value}");
        assert!(!ValueKind::stored_accepts(&stored, &value), "{value}");
    }
}
