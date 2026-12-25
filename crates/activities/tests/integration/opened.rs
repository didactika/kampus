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
// -----------------------------------------------------------------------------//! What a type asks of a course module: who opens it, whether it is open now, whose work somebody looks at, and what the
//! list of the activities of a course tells.

use kampus_access::{Actor, PrincipalId, ScopeId};
use kampus_activities::{ModuleId, Values, Window};
use kampus_common::Timestamp;
use kampus_courses::permissions::GROUPS_ACCESS_ALL;
use kampus_courses::{GroupFields, GroupId, GroupVisibility};
use serde_json::json;

use crate::exceptions::QUIZ;
use crate::lifecycle::NOTEBOOK;
use crate::rules::{World, world};

/// A moment of the first of January of 2030, by its hour.
fn at(hour: u8) -> Timestamp {
    Timestamp::parse_rfc3339(&format!("2030-01-01T{hour:02}:00:00Z")).unwrap()
}

#[test]
fn a_moment_is_early_open_late_or_closed() {
    let values = Values {
        opens_at: Some(at(8)),
        due_at: Some(at(12)),
        cutoff_at: Some(at(18)),
        ..Values::default()
    };
    for (hour, window) in [
        (7, Window::Early),
        (8, Window::Open),
        (12, Window::Late),
        (18, Window::Closed),
    ] {
        assert_eq!(values.window(at(hour)), window, "{hour}");
    }
    assert_eq!(Values::default().window(at(1)), Window::Open);
    let closes = Values {
        closes_at: Some(at(9)),
        ..Values::default()
    };
    assert_eq!(closes.window(at(9)), Window::Closed);
}

/// The principal of an actor.
pub(crate) fn person(actor: &Actor) -> PrincipalId {
    let Actor::Principal(person) = actor else {
        panic!("a person")
    };
    *person
}

impl World {
    /// Makes a group of the course with the learner in it or not.
    pub(crate) async fn group(&self, name: &str, with_learner: bool) -> GroupId {
        let fields = GroupFields {
            name: name.to_owned(),
            code: None,
            description: None,
            section: None,
            visibility: GroupVisibility::Everyone,
        };
        let made = self
            .courses
            .create_group(&self.admin, self.course.id, fields)
            .await
            .unwrap();
        if with_learner {
            self.courses
                .add_member(&self.admin, made.id, person(&self.learner))
                .await
                .unwrap();
        }
        made.id
    }

    /// Sets how the groups of a scope work.
    pub(crate) async fn set_group_mode(&self, scope: ScopeId, mode: &str) {
        let access = kampus_access::Access::new(
            self.db.clone(),
            std::sync::Arc::new(kampus_common::clock::SystemClock),
        );
        kampus_settings::Settings::new(self.db.clone(), access)
            .set(&self.admin, "courses.group_mode", scope, json!(mode), false, None)
            .await
            .unwrap();
    }

    /// Whose work somebody looks at in a course module.
    async fn whose(
        &self,
        who: &Actor,
        id: ModuleId,
        group: Option<GroupId>,
    ) -> Result<Option<usize>, String> {
        let module = self.activities.module(who, id).await.unwrap();
        self.activities
            .reviewed(who, HELD, (self.course.id, &module), group)
            .await
            .map(|people| people.map(|p| p.len()))
            .map_err(|error| error.code().to_owned())
    }
}

/// A permission everyone who takes part in the course holds.
const HELD: &str = "courses.course.view";

#[tokio::test]
async fn in_separate_groups_somebody_looks_at_the_work_of_their_own_only() {
    let w = world().await;
    let quiz = w.add_quiz().await;
    let mine = w.group("Red", true).await;
    let other = w.group("Blue", false).await;
    assert_eq!(
        w.whose(&w.learner, quiz, None).await,
        Ok(None),
        "without groups, everyone"
    );

    let scope = w.activities.scope_of(quiz).await.unwrap();
    w.set_group_mode(scope, "separate").await;
    assert_eq!(w.whose(&w.learner, quiz, None).await, Ok(Some(1)));
    assert_eq!(w.whose(&w.learner, quiz, Some(mine)).await, Ok(Some(1)));
    assert_eq!(
        w.whose(&w.learner, quiz, Some(other)).await,
        Err("activities.group_not_yours".to_owned())
    );
    assert_eq!(
        w.whose(&w.admin, quiz, None).await,
        Ok(None),
        "{GROUPS_ACCESS_ALL} sees beyond"
    );
    assert_eq!(w.whose(&w.admin, quiz, Some(other)).await, Ok(Some(0)));

    w.set_group_mode(scope, "visible").await;
    assert_eq!(w.whose(&w.learner, quiz, None).await, Ok(None));
    assert_eq!(w.whose(&w.learner, quiz, Some(other)).await, Ok(Some(0)));

    let copy = w
        .activities
        .copy_module(
            &w.admin,
            quiz,
            w.second.id,
            kampus_courses::Place::Last,
            &w.services,
        )
        .await
        .unwrap();
    let mode = w.courses.group_mode(copy.scope).await.unwrap();
    assert_eq!(
        mode,
        kampus_courses::GroupMode::Visible,
        "a copy works as the original"
    );
    w.drop().await;
}

#[tokio::test]
async fn a_course_module_is_opened_as_what_it_is_with_the_dates_of_the_person() {
    let w = world().await;
    let quiz = w.add_quiz().await;
    let opened = w
        .activities
        .opened(&w.learner, quiz, QUIZ, &w.services)
        .await
        .unwrap();
    assert_eq!((opened.course, opened.values.attempts), (w.course.id, Some(1)));
    let other = w
        .activities
        .opened(&w.learner, quiz, NOTEBOOK, &w.services)
        .await
        .unwrap_err();
    assert_eq!(other.code(), "activities.module_not_found");

    let told = w
        .activities
        .overview(&w.learner, w.course.id, &w.services)
        .await
        .unwrap();
    assert_eq!(told.len(), 1);
    assert_eq!((told[0].module, told[0].values.attempts), (quiz, Some(1)));
    assert_eq!(
        (told[0].mine, told[0].handed_in),
        (None, None),
        "a type without a summary has none"
    );
    w.drop().await;
}
