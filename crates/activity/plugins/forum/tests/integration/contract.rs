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
// @package   kampus-activity-forum
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! A forum keeps what every activity promises.

use serde_json::json;

use super::support::kit::{Subject, keeps_the_contract};
use super::support::site::{Answer, Site};
use super::world::{TYPE, answers, starts};

#[tokio::test]
async fn a_forum_keeps_what_every_activity_promises() {
    keeps_the_contract(&Subject {
        code: TYPE,
        settings: || json!({ "about": "<p>Ask here.</p>" }),
        prepare: None,
        read: Some("/activity_forum/forums/{module}"),
        take_part: Some(|site, module, session| Box::pin(talk(site, module, session))),
    })
    .await;
}

/// Starts a discussion and answers in it.
async fn talk(site: &Site, module: &str, session: &str) -> Answer {
    let started = starts(site, module, session, "The exam").await;
    let Some(discussion) = started.body[0].as_str() else {
        return started;
    };
    let first = answers(site, discussion, session, json!({ "body": "<p>When?</p>" }))
        .await
        .ok();
    let deeper = json!({ "body": "<p>In June</p>", "parent": first.id() });
    answers(site, discussion, session, deeper).await
}
