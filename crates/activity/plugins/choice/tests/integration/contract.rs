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
// @package   kampus-activity-choice
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! A choice keeps what every activity promises.

use serde_json::json;

use super::support::kit::{Subject, keeps_the_contract};
use super::world::{TUESDAY, TYPE, choose, days};

#[tokio::test]
async fn a_choice_keeps_what_every_activity_promises() {
    keeps_the_contract(&Subject {
        code: TYPE,
        settings: || days(5, &json!({ "results": "always", "named": true })),
        prepare: None,
        read: Some("/activity_choice/choices/{module}"),
        take_part: Some(|site, module, session| Box::pin(choose_tuesday(site, module, session))),
    })
    .await;
}

/// Chooses Tuesday.
async fn choose_tuesday(
    site: &super::support::site::Site,
    module: &str,
    session: &str,
) -> super::support::site::Answer {
    choose(site, module, session, &[TUESDAY]).await
}
