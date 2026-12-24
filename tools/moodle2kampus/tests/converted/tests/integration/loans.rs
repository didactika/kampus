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
// @package   tools/moodle2kampus
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The converted register of loans: the functions the converter wrote do what those of the plugin did.

use kampus_access::{Access, Actor, PrincipalId};
use kampus_common::{Clock, SystemClock};
use kampus_events::Events;
use kampus_local_loans::{Loans, MODULE, model::messages};
use kampus_module::{Event, Module};
use kampus_notify::Notify;
use kampus_server::wiring::registry::MODULES;
use kampus_settings::Settings;
use serde_json::{Value, json};
use uuid::Uuid;

use crate::support::site::{Course, Person, Site, site};

/// The plugin, as a site takes it.
static LOANS: Module = MODULE;

/// A course that lends something to a learner who takes part in it.
struct Stage {
    /// The site.
    site: Site,
    /// The service of the plugin.
    loans: Loans,
    /// The course.
    course: Course,
    /// The learner.
    learner: Person,
    /// What it lends.
    item: Uuid,
}

/// Makes it.
async fn stage() -> Stage {
    let site = site().await.with_plugin(&LOANS).await;
    let modules: Vec<&Module> = MODULES.iter().copied().chain([&LOANS]).collect();
    let access: Access = site.context.service().unwrap();
    access.sync_modules(&modules).await.unwrap();
    Events::new(site.db.clone())
        .sync_declarations(&modules)
        .await
        .unwrap();
    Settings::new(site.db.clone(), access)
        .sync_declarations(&modules)
        .await
        .unwrap();
    Notify::new(site.db.clone())
        .sync_declarations(&modules)
        .await
        .unwrap();
    let course = site.course("LOANS").await;
    let learner = site.person("lea").await;
    site.enrol(&course, "learner", &[&learner]).await;
    let loans: Loans = site.context.service().unwrap();
    let item = loans
        .add_item(
            &site.administrator,
            course.id.parse().unwrap(),
            "CAM",
            "A camera",
            2,
        )
        .await
        .unwrap();
    Stage {
        site,
        loans,
        course,
        learner,
        item,
    }
}

impl Stage {
    /// One value the database answers over the tables of the plugin.
    async fn asked(&self, what: &str) -> Value {
        let schema = self.site.db.prefix().schema("local_loans");
        sqlx::query_scalar(sqlx::AssertSqlSafe(what.replace("{}", &schema)))
            .fetch_one(self.site.db.pool())
            .await
            .unwrap()
    }

    /// Lends the thing to somebody for a week.
    async fn lend(&self, actor: &Actor, account: Uuid) -> kampus_common::Result<Uuid> {
        self.lend_for(actor, account, 7).await
    }

    /// Lends the thing to somebody for some days.
    async fn lend_for(&self, actor: &Actor, account: Uuid, days: i64) -> kampus_common::Result<Uuid> {
        let asked = messages::Lend {
            item_id: self.item,
            account_id: account,
            days,
        };
        self.loans.lend(actor, &asked).await.map(|answer| answer.id)
    }
}

#[tokio::test]
async fn what_is_lent_has_its_term_and_its_event() {
    let s = stage().await;
    let loan = s.lend(&s.site.administrator, s.learner.id).await.unwrap();
    assert!(s.loans.has_loan(s.item, s.learner.id).await.unwrap());
    assert_eq!(s.loans.count_loans(s.item).await.unwrap(), 1);
    assert_eq!(
        s.asked("select to_jsonb(extract(epoch from due_at - lent_at)::bigint) from {}.loan")
            .await,
        json!(7 * 86_400)
    );
    let events = s.site.db.prefix().schema("events");
    let carried: Value = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "select payload from {events}.\"event\" where type_code = 'local_loans.item_lent'"
    )))
    .fetch_one(s.site.db.pool())
    .await
    .unwrap();
    assert_eq!(carried, json!({ "item": s.item, "account": s.learner.id }));
    s.loans.take_back(loan).await.unwrap();
    assert!(!s.loans.has_loan(s.item, s.learner.id).await.unwrap());
    s.loans.delete_item(s.item).await.unwrap();
    assert_eq!(
        s.loans.get_item(s.item).await.unwrap_err().code(),
        "local_loans.item_missing"
    );
    assert_eq!(s.loans.count_loans(s.item).await.unwrap(), 0);
    s.site.drop().await;
}

#[tokio::test]
async fn a_term_nobody_lives_to_see_stops_at_the_last_date() {
    let s = stage().await;
    let of = "date_part('year', due_at at time zone 'utc')::int";
    let due = format!("select to_jsonb({of}) from {{}}.loan where returned_at is null");
    for (days, year) in [(i64::MAX, 9_999), (i64::MIN, 1)] {
        let loan = s
            .lend_for(&s.site.administrator, s.learner.id, days)
            .await
            .unwrap();
        assert_eq!(s.asked(&due).await, json!(year));
        s.loans.take_back(loan).await.unwrap();
    }
    s.site.drop().await;
}

#[tokio::test]
async fn what_the_plugin_refused_is_refused_and_leaves_nothing() {
    let s = stage().await;
    let course = s.course.id.parse().unwrap();
    let learner = Actor::Principal(PrincipalId::from_uuid(s.learner.id));
    assert!(!s.loans.can_manage(&learner, course).await.unwrap());
    let refused = s.lend(&learner, s.learner.id).await.unwrap_err();
    assert_eq!(refused.kind(), kampus_common::ErrorKind::PermissionDenied);
    let stranger = s.site.person("noa").await;
    let refused = s.lend(&s.site.administrator, stranger.id).await.unwrap_err();
    assert_eq!(refused.code(), "local_loans.notenrolled");
    assert_eq!(s.asked("select to_jsonb(count(*)) from {}.loan").await, json!(0));
    let asked = messages::GetItems { course_id: course };
    let items = s.loans.get_items(&learner, &asked).await.unwrap();
    assert_eq!(items.len(), 1);
    assert_eq!((items[0].id, items[0].code.as_str()), (s.item, "CAM"));
    s.site.drop().await;
}

#[tokio::test]
async fn who_leaves_a_course_gives_back_what_they_had() {
    let s = stage().await;
    s.lend(&s.site.administrator, s.learner.id).await.unwrap();
    let event = |payload: Value| Event {
        id: Uuid::now_v7(),
        code: "enrol.enrolment_ended".to_owned(),
        version: 1,
        scope: None,
        actor: None,
        object: None,
        payload,
        occurred_at: SystemClock.now(),
        depth: 0,
    };
    let refused = s.loans.enrolment_deleted(&event(json!({}))).await.unwrap_err();
    assert_eq!(refused.code(), "local_loans.event_incomplete");
    s.loans
        .enrolment_deleted(&event(json!({ "course": s.course.id, "account": s.learner.id })))
        .await
        .unwrap();
    assert!(!s.loans.has_loan(s.item, s.learner.id).await.unwrap());
    s.site.drop().await;
}
