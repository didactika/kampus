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

//! What a person wrote is theirs: it is given to them, and it goes without breaking what others said; and who took part is
//! told to the progress and to the list of activities.

use kampus_activity::TakingPartAsk;
use kampus_module::PrivacyRun;
use serde_json::json;

use super::support::site::{Course, Person, Site, site};
use super::world::{deletes, first, forum, learners, listed, messages, say, start, texts};

/// Erases what the forums keep of somebody.
async fn erase(site: &Site, person: &Person) {
    let handler = kampus_activity_forum::MODULE.privacy_handlers[0];
    (handler.erase)(PrivacyRun {
        category: handler.code,
        account: person.id,
        services: &site.context,
        purge: true,
    })
    .await
    .unwrap();
}

#[tokio::test]
async fn what_somebody_wrote_goes_and_what_others_answered_stays() {
    let site = site().await;
    let course = site.course("O1").await;
    let [lea, tom] = learners(&site, &course, ["lea", "tom"]).await;
    let module = forum(&site, &course, json!({})).await;
    let shared = start(&site, &module, &lea.session, "Shared").await;
    let one = say(&site, &shared, &lea.session, ("Mine", None)).await;
    say(&site, &shared, &tom.session, ("His", Some(&one))).await;
    say(&site, &shared, &lea.session, ("Alone", None)).await;
    start(&site, &module, &lea.session, "Only mine").await;
    erase(&site, &lea).await;
    let list = listed(&site, &module, &tom.session).await;
    assert_eq!(list["total"], 1, "what only they wrote goes whole: {list}");
    let row = &list["items"][0];
    assert_eq!(
        (&row["title"], &row["author"], &row["answers"]),
        (&json!(null), &json!(null), &json!(1))
    );
    assert_eq!(row["last"]["author"]["name"], "tom");
    let page = messages(&site, &shared, &tom.session, "").await;
    assert_eq!(texts(&page["items"], "body"), ["", "<p>His</p>"]);
    assert_eq!(
        (&page["first"]["deleted"], &page["first"]["body"]),
        (&json!(true), &json!(""))
    );
    site.drop().await;
}

/// Where a learner stands in the forum of the list of activities.
async fn stands(site: &Site, course: &Course, session: &str) -> serde_json::Value {
    let path = format!("/activities/courses/{}/overview", course.id);
    site.get(session, &path).await.ok().body
}

/// Who the reports say took part in a forum.
async fn took_part(site: &Site, module: &str) -> Vec<String> {
    let declared = kampus_activity_forum::MODULE.activity_types[0]
        .taking_part
        .unwrap();
    let ask = TakingPartAsk {
        module: module.parse().unwrap(),
        services: &site.context,
    };
    let found = (declared.read)(ask).await.unwrap().unwrap();
    found.keys().map(ToString::to_string).collect()
}

#[tokio::test]
async fn who_took_part_is_told_until_nothing_of_theirs_is_left() {
    let site = site().await;
    let course = site.course("O2").await;
    let [lea] = learners(&site, &course, ["lea"]).await;
    let module = forum(&site, &course, json!({})).await;
    assert!(
        stands(&site, &course, &lea.session)
            .await
            .to_string()
            .contains("\"nothing\"")
    );
    let discussion = start(&site, &module, &lea.session, "The exam").await;
    assert!(
        stands(&site, &course, &lea.session)
            .await
            .to_string()
            .contains("\"handed_in\"")
    );
    assert_eq!(took_part(&site, &module).await, [lea.id.to_string()]);
    let message = first(&site, &discussion, &lea.session).await["id"]
        .as_str()
        .unwrap()
        .to_owned();
    deletes(&site, &message, &lea.session).await.ok();
    assert!(
        stands(&site, &course, &lea.session)
            .await
            .to_string()
            .contains("\"nothing\"")
    );
    assert_eq!(took_part(&site, &module).await, Vec::<String>::new());
    site.drop().await;
}
