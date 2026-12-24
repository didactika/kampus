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
// @package   kampus-progress
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// -----------------------------------------------------------------------------//! What a course module asks for along its life: a copy asks for the same, one that starts again has nobody's progress,
//! and what people did comes back with those who are here.

use kampus_activities::{Activities, ModuleId};
use kampus_courses::Place;
use kampus_module::{Identities, ServiceContext};
use kampus_progress::{RuleKind, State};

use crate::world::{World, who, world};

/// The modules of these tests.
static MODULES: &[&kampus_module::Module] = &[&kampus_activities::MODULE, &kampus_progress::MODULE];

/// The activities, with progress among the modules that follow a course module.
fn followed(w: &World) -> (Activities, ServiceContext) {
    let activities = w.activities.clone().with_modules(MODULES);
    let services = ServiceContext::default()
        .with(activities.clone())
        .with(w.progress.clone());
    (activities, services)
}

impl World {
    /// Where a learner stands on a course module.
    async fn stands(&self, module: ModuleId) -> State {
        let lea = who(&self.lea);
        self.progress
            .state_of(&self.admin, module, lea)
            .await
            .unwrap()
            .state
    }
}

#[tokio::test]
async fn a_copy_asks_for_the_same_and_a_reset_leaves_nobody_done() {
    let w = world().await;
    let (activities, services) = followed(&w);
    let page = w.page("Chapter 1").await;
    w.progress
        .define_rules(&w.admin, page.id, vec![RuleKind::View, RuleKind::Manual])
        .await
        .unwrap();
    w.progress.view(&w.lea, page.id).await.unwrap();
    w.progress.mark(&w.lea, page.id, true).await.unwrap();
    assert_eq!(w.stands(page.id).await, State::Done);

    let copy = activities
        .copy_module(&w.admin, page.id, page.section, Place::Last, &services)
        .await
        .unwrap();
    let rules = w.progress.rules(&w.admin, copy.id).await.unwrap();
    assert_eq!(rules, w.progress.rules(&w.admin, page.id).await.unwrap());
    assert_eq!(w.stands(copy.id).await, State::NotStarted);

    activities
        .reset_module(&w.admin, page.id, &services)
        .await
        .unwrap();
    assert_eq!(w.stands(page.id).await, State::NotStarted);
    assert_eq!(w.progress.rules(&w.admin, page.id).await.unwrap().len(), 2);
    w.drop().await;
}

#[tokio::test]
async fn progress_comes_back_with_the_people_who_are_here() {
    let w = world().await;
    let (activities, services) = followed(&w);
    let page = w.page("Chapter 1").await;
    let decided = w.page("Chapter 2").await;
    let lea = who(&w.lea);
    for module in [page.id, decided.id] {
        w.progress
            .define_rules(&w.admin, module, vec![RuleKind::Manual])
            .await
            .unwrap();
    }
    w.progress.mark(&w.lea, page.id, true).await.unwrap();
    w.progress
        .set_exception(&w.admin, decided.id, lea, State::Done, "Read in class")
        .await
        .unwrap();
    for module in [page.id, decided.id] {
        for (known, state) in [(true, State::Done), (false, State::NotStarted)] {
            let out = activities
                .export_module(&w.admin, module, &services)
                .await
                .unwrap();
            let mut here = Identities::default();
            if known {
                here.insert(Identities::ACCOUNT, lea.as_uuid(), lea.as_uuid());
            }
            let back = activities
                .import_module(&w.admin, (page.section, Place::Last), &out, &mut here, &services)
                .await
                .unwrap();
            let mut after = None;
            loop {
                let part = activities
                    .export_people(&w.admin, module, after.as_ref(), &services)
                    .await
                    .unwrap();
                activities
                    .import_people(&w.admin, back.id, &part, &mut here, &services)
                    .await
                    .unwrap();
                after = part.next;
                if after.is_none() {
                    break;
                }
            }
            w.progress.recalculate().await.unwrap();
            assert_eq!(w.stands(back.id).await, state, "{known}");
            assert_eq!(
                w.progress.rules(&w.admin, back.id).await.unwrap(),
                [RuleKind::Manual]
            );
        }
    }
    w.drop().await;
}

#[tokio::test]
async fn a_submission_counts_in_the_transaction_that_keeps_it_and_may_be_taken_back() {
    let w = world().await;
    let page = w.page("Chapter 1").await;
    w.progress
        .define_rules(&w.admin, page.id, vec![RuleKind::Submit])
        .await
        .unwrap();
    let lea = who(&w.lea);
    let mut tx = w.db.begin().await.unwrap();
    let state = w
        .progress
        .notify_submission_in(&mut tx, page.id, lea)
        .await
        .unwrap();
    assert_eq!(state.state, State::Done);
    drop(tx);
    assert_eq!(
        w.stands(page.id).await,
        State::NotStarted,
        "what was not kept does not count"
    );
    let mut tx = w.db.begin().await.unwrap();
    w.progress
        .notify_submission_in(&mut tx, page.id, lea)
        .await
        .unwrap();
    tx.commit().await.unwrap();
    assert_eq!(w.stands(page.id).await, State::Done);
    let mut tx = w.db.begin().await.unwrap();
    w.progress
        .withdraw_submission_in(&mut tx, page.id, lea)
        .await
        .unwrap();
    tx.commit().await.unwrap();
    assert_eq!(w.stands(page.id).await, State::NotStarted);
    w.drop().await;
}

#[tokio::test]
async fn what_somebody_hands_in_for_others_counts_for_them() {
    let w = world().await;
    let page = w.page("Chapter 1").await;
    w.progress
        .define_rules(&w.admin, page.id, vec![RuleKind::Submit])
        .await
        .unwrap();
    let lea = who(&w.lea);
    for (submitted, state) in [(true, State::Done), (false, State::NotStarted)] {
        for people in [&[][..], &[lea], &[lea]] {
            let mut tx = w.db.begin().await.unwrap();
            w.progress
                .set_submitted_in(&mut tx, page.id, people, submitted)
                .await
                .unwrap();
            tx.commit().await.unwrap();
        }
        w.progress.recalculate().await.unwrap();
        assert_eq!(w.stands(page.id).await, state);
    }
    w.drop().await;
}
