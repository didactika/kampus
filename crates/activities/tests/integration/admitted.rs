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
//! Who, of many people, opens a course module: the same as if each tried to.

use std::collections::BTreeSet;

use kampus_access::{Actor, PrincipalId};
use kampus_activities::{ModuleId, Restricted};
use kampus_courses::{SectionFields, Visibility};
use serde_json::json;

use crate::opened::person;
use crate::rules::{World, when, world};

/// The type of a page.
const PAGE: &str = "activities.page";

/// Who opens a page of those of the world, which is the same as if each tried.
async fn who(w: &World, id: ModuleId) -> BTreeSet<PrincipalId> {
    let all = [&w.admin, &w.learner];
    let people: Vec<PrincipalId> = all.iter().map(|actor| person(actor)).collect();
    let found = w.activities.admitted(id, PAGE, &people, &w.services).await;
    let found = found.unwrap().unwrap().people;
    for actor in all {
        let opens = w.activities.opened(actor, id, PAGE, &w.services).await.is_ok();
        assert_eq!(found.contains(&person(actor)), opens);
    }
    found
}

#[tokio::test]
async fn many_people_open_what_each_of_them_would() {
    let w = world().await;
    let (admin, learner) = (person(&w.admin), person(&w.learner));
    let both = BTreeSet::from([admin, learner]);
    let page = w.add_page(&w.second, "Read").await;
    assert_eq!(who(&w, page.id).await, both);
    let stranger = PrincipalId::generate();
    let only = w
        .activities
        .admitted(page.id, PAGE, &[stranger], &w.services)
        .await;
    assert!(
        only.unwrap().unwrap().people.is_empty(),
        "somebody of another place"
    );

    let on = async |opens: &str| {
        let only = when("activities.date", json!({ "opens_at": opens }));
        w.activities
            .set_conditions(
                &w.admin,
                Restricted::Section(w.second.id),
                Some(only),
                &w.services,
            )
            .await
            .unwrap();
    };
    on("2090-01-01T00:00:00Z").await;
    assert_eq!(
        who(&w, page.id).await,
        BTreeSet::from([admin]),
        "the conditions of its section count"
    );
    on("2020-01-01T00:00:00Z").await;
    assert_eq!(who(&w, page.id).await, both);

    let hidden = SectionFields {
        title: Some("Unit 2".to_owned()),
        summary: None,
        visibility: Visibility::Hidden,
    };
    w.courses
        .update_section(&w.admin, w.second.id, hidden, None)
        .await
        .unwrap();
    assert_eq!(who(&w, page.id).await, BTreeSet::from([admin]));
    w.drop().await;
}

#[tokio::test]
async fn nobody_opens_what_is_gone_or_is_something_else() {
    let w = world().await;
    let people = [person(&w.admin)];
    let quiz = w.add_quiz().await;
    let page = w.add_page(&w.first, "Read").await;
    w.activities.delete_module(&w.admin, page.id).await.unwrap();
    for id in [quiz, page.id, ModuleId::generate()] {
        let found = w.activities.admitted(id, PAGE, &people, &w.services).await;
        assert!(found.unwrap().is_none());
    }
    let ghost = Actor::Principal(PrincipalId::generate());
    assert!(
        w.activities
            .opened(&ghost, quiz, PAGE, &w.services)
            .await
            .is_err()
    );
    w.drop().await;
}
