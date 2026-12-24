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
// @package   kampus-activity-assignment
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! An assignment keeps what every activity promises.

use serde_json::json;

use super::support::kit::{Subject, keeps_the_contract};
use super::support::site::{Answer, Site};
use super::world::{TYPE, WORK, save, scope, send};

#[tokio::test]
async fn an_assignment_keeps_what_every_activity_promises() {
    keeps_the_contract(&Subject {
        code: TYPE,
        settings: || json!({ "about": "<p>Tell your summer.</p>", "hand_in": "both", "drafts": true }),
        prepare: None,
        read: Some("/activity_assignment/assignments/{module}"),
        take_part: Some(|site, module, session| Box::pin(hand_in_a_file(site, module, session))),
    })
    .await;
}

/// Hands in a text and a file, when it may be sent.
async fn hand_in_a_file(site: &Site, module: &str, session: &str) -> Answer {
    let scope = scope(site, module).await;
    let asked = json!({ "area": WORK, "scope": scope, "name": "summer.txt", "size": 10 });
    let opened = site.post(session, "/files/uploads", asked).await;
    if !opened.status.is_success() {
        return opened;
    }
    let file = send(site, module, session, WORK, "summer.txt").await;
    let work = json!({ "text": "<p>The sea</p>", "files": [file], "hand_in": true });
    save(site, module, session, 0, work).await
}
