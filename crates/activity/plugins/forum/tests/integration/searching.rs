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

//! What was written is found by its words.

use axum::http::StatusCode;
use serde_json::{Value, json};

use super::support::site::{Site, site};
use super::world::{at, deletes, first, forum, learners, refused, say, start};

/// What a search finds.
async fn found(site: &Site, module: &str, session: &str, search: &str) -> Vec<Value> {
    let search = search
        .replace(' ', "%20")
        .replace('%', "%25")
        .replace("%2520", "%20");
    let answer = site
        .get(session, &at(module, &format!("/search?search={search}")))
        .await
        .ok();
    answer.body.as_array().unwrap().clone()
}

#[tokio::test]
async fn a_message_is_found_by_its_words_whatever_their_accents() {
    let site = site().await;
    let course = site.course("S1").await;
    let [lea] = learners(&site, &course, ["lea"]).await;
    let module = forum(&site, &course, json!({})).await;
    let exam = start(&site, &module, &lea.session, "Examen de Física").await;
    let long = format!(
        "{} The <b>Quantum</b> part &amp; more {}",
        "before ".repeat(40),
        "after ".repeat(80)
    );
    let message = say(&site, &exam, &lea.session, (&long, None)).await;
    start(&site, &module, &lea.session, "100% sure").await;
    let one = found(&site, &module, &lea.session, "quantum part").await;
    assert_eq!(one.len(), 1);
    assert_eq!(
        (&one[0]["message"], &one[0]["title"]),
        (&json!(message), &json!("Examen de Física"))
    );
    let around = one[0]["around"].as_str().unwrap();
    assert!(around.contains("The Quantum part & more"), "{around}");
    assert!(
        around.starts_with('\u{2026}') && around.ends_with('\u{2026}'),
        "{around}"
    );
    assert_eq!(
        found(&site, &module, &lea.session, "fisica").await.len(),
        1,
        "by the title"
    );
    assert_eq!(
        found(&site, &module, &lea.session, "quantum fisica").await.len(),
        0
    );
    assert_eq!(found(&site, &module, &lea.session, "0%").await.len(), 1);
    assert_eq!(found(&site, &module, &lea.session, "_u").await.len(), 0);
    let short = site.get(&lea.session, &at(&module, "/search?search=a")).await;
    refused(&short, StatusCode::UNPROCESSABLE_ENTITY, "search_invalid");
    deletes(&site, &message, &lea.session).await.ok();
    assert_eq!(found(&site, &module, &lea.session, "quantum").await.len(), 0);
    let _ = first(&site, &exam, &lea.session).await;
    site.drop().await;
}
