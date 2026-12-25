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
// @package   kampus-reports
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! Reports sent each week or month: when, of which days, to whom, with whose rights, and who is told when somebody is
//! left out.

use std::sync::Arc;

use kampus_access::{Actor, Value as Held};
use kampus_common::{ErrorKind, FixedClock, Timestamp};
use kampus_module::{PrivacyRun, ReportChoices};
use kampus_notify::Notify;
use kampus_reports::service::schedule::Arrangement;
use kampus_reports::{Every, ExportState, Reports, Schedule, ScheduleId};
use serde_json::{Value, json};

use crate::world::{World, who, world};

/// The report of the campus, which takes a period and tells of months too.
const LENT: &str = "library.lent";

/// One that takes a period and tells of what happened in it.
const RETURNED: &str = "library.returned";

/// A Wednesday at noon.
const WEDNESDAY: &str = "2026-03-04T12:00:00Z";

/// An instant.
fn at(text: &str) -> Timestamp {
    Timestamp::parse_rfc3339(text).unwrap()
}

/// What is arranged about a report for some people.
fn to(every: Every, people: &[&Actor]) -> Arrangement {
    Arrangement {
        choices: ReportChoices::default(),
        every,
        people: people.iter().map(|person| who(person)).collect(),
    }
}

/// The world with a clock of its own, in a campus of Madrid.
struct Sending {
    /// The world.
    w: World,
    /// The service, with the clock.
    reports: Reports,
    /// The clock.
    clock: Arc<FixedClock>,
}

/// A campus in Madrid on a Wednesday.
async fn sending() -> Sending {
    let w = Box::pin(world()).await;
    w.set("customise.time_zone", json!("Europe/Madrid")).await;
    let clock = Arc::new(FixedClock::new(at(WEDNESDAY)));
    let reports = w.reports.clone().with_clock(clock.clone());
    Sending { w, reports, clock }
}

impl Sending {
    /// Has a report sent by the administrator.
    async fn arranged(&self, report: &str, made: &Arrangement) -> kampus_common::Result<Schedule> {
        self.reports
            .arrange(&self.w.admin, (self.w.campus, report), made)
            .await
    }

    /// Goes to an instant and does what the jobs do then; gives how many reports were begun.
    async fn goes_to(&self, instant: &str) -> u64 {
        self.clock.set(at(instant));
        let begun = self.reports.begin_sending(&self.w.services).await.unwrap();
        self.reports.run_exports(&self.w.services).await.unwrap();
        self.reports.end_sending(&self.w.services).await.unwrap();
        begun
    }

    /// The notices of a type somebody has.
    async fn told(&self, of: &str, person: &Actor) -> Vec<Value> {
        let notify: Notify = self.w.services.service().unwrap();
        let inbox = notify.inbox(person, false, 50, None).await.unwrap();
        inbox
            .notifications
            .into_iter()
            .filter(|one| one.type_code == of)
            .map(|one| one.payload)
            .collect()
    }

    /// Sets what the managers hold of the permission of the reports of the campus.
    async fn managers_hold(&self, value: Option<Held>) {
        let role = self.w.role("manager").await;
        let permission = kampus_identity::permissions::ACCOUNT_READ;
        self.w
            .access
            .set_override(&self.w.admin, self.w.campus, role, permission, value)
            .await
            .unwrap();
    }
}

#[tokio::test]
async fn a_report_goes_each_monday_or_first_of_the_month_at_six_in_the_campus() {
    let s = sending().await;
    let week = s.arranged(LENT, &to(Every::Week, &[&s.w.admin])).await.unwrap();
    assert_eq!(week.next_at, at("2026-03-09T05:00:00Z"));
    let month = s.arranged(LENT, &to(Every::Month, &[&s.w.admin])).await.unwrap();
    assert_eq!(
        month.next_at,
        at("2026-04-01T04:00:00Z"),
        "summer time began in between"
    );
    assert_eq!(s.goes_to("2026-03-09T04:59:00Z").await, 0);
    assert_eq!(s.goes_to("2026-03-09T05:10:00Z").await, 1);
    assert_eq!(s.goes_to("2026-03-09T05:25:00Z").await, 0, "each time once");
    let left = s.reports.schedules(&s.w.admin, s.w.campus).await.unwrap();
    assert_eq!(
        (left[0].id, left[0].next_at),
        (week.id, at("2026-03-16T05:00:00Z"))
    );
    assert_eq!(
        s.goes_to("2026-04-20T09:00:00Z").await,
        2,
        "weeks without a server are sent once"
    );
    s.w.drop().await;
}

#[tokio::test]
async fn what_is_sent_tells_of_the_week_or_the_month_that_ended_and_keeps_the_other_choices() {
    let s = sending().await;
    let mut made = to(Every::Week, &[&s.w.admin]);
    made.choices.from = Some("2025-01-01".parse().unwrap());
    let week = s.arranged(RETURNED, &made).await.unwrap();
    assert_eq!(
        week.choices,
        ReportChoices::default(),
        "the period is that of each time"
    );
    s.arranged(RETURNED, &to(Every::Month, &[&s.w.admin]))
        .await
        .unwrap();
    let mut late = to(Every::Month, &[&s.w.admin]);
    late.choices.show = Some("late".to_owned());
    s.arranged(LENT, &late).await.unwrap();
    s.goes_to("2026-03-09T05:00:00Z").await;
    s.goes_to("2026-04-01T04:00:00Z").await;
    let files = s.reports.exports(&s.w.admin, s.w.campus).await.unwrap();
    let days = |report: &str| {
        let mut all: Vec<_> = files
            .iter()
            .filter(|file| file.report == report)
            .map(|file| {
                assert!(file.sent);
                let day =
                    |day: Option<kampus_common::Day>| day.map_or_default(|day| day.to_string());
                (
                    day(file.choices.from),
                    day(file.choices.to),
                    file.choices.show.clone(),
                )
            })
            .collect();
        all.sort();
        all
    };
    let days_of = |from: &str, to: &str| (from.to_owned(), to.to_owned(), None);
    assert_eq!(
        days(RETURNED),
        [
            days_of("2026-03-01", "2026-03-31"),
            days_of("2026-03-02", "2026-03-08"),
            days_of("2026-03-23", "2026-03-29"),
        ]
    );
    assert_eq!(
        days(LENT),
        [(String::new(), String::new(), Some("late".to_owned()))],
        "one that tells of month after month is sent whole"
    );
    s.w.drop().await;
}

#[tokio::test]
async fn each_receives_a_file_of_their_own_and_is_told_where_it_is() {
    let s = sending().await;
    let manager = s.w.somebody("manager", s.w.campus).await;
    s.arranged(LENT, &to(Every::Week, &[&s.w.admin, &manager]))
        .await
        .unwrap();
    s.goes_to("2026-03-09T05:00:00Z").await;
    for person in [&s.w.admin, &manager] {
        let files = s.reports.exports(person, s.w.campus).await.unwrap();
        assert_eq!(
            (files.len(), files[0].state, files[0].sent),
            (1, ExportState::Completed, true)
        );
        let told = s.told("reports.sent", person).await;
        assert_eq!(told.len(), 1);
        assert_eq!(told[0]["about"], "Books lent");
        assert_eq!(told[0]["report"], LENT);
        assert_eq!(
            told[0]["link"],
            "https://campus.example.org/admin/reports/library.lent"
        );
    }
    let mine = s.reports.exports(&s.w.admin, s.w.campus).await.unwrap()[0]
        .file
        .unwrap();
    assert!(
        !s.reports
            .export_readable(mine, Some(who(&manager).as_uuid()))
            .await
            .unwrap()
    );
    assert_eq!(s.told("reports.not_sent", &s.w.admin).await.len(), 0);
    s.w.drop().await;
}

#[tokio::test]
async fn whoever_may_no_longer_read_it_gets_nothing_and_the_owner_is_told_once() {
    let s = sending().await;
    let manager = s.w.somebody("manager", s.w.campus).await;
    s.arranged(LENT, &to(Every::Week, &[&s.w.admin, &manager]))
        .await
        .unwrap();
    s.managers_hold(Some(Held::Deny)).await;
    s.goes_to("2026-03-09T05:00:00Z").await;
    assert_eq!(s.told("reports.sent", &manager).await.len(), 0);
    assert_eq!(
        s.told("reports.sent", &s.w.admin).await.len(),
        1,
        "the others still receive it"
    );
    let told = s.told("reports.not_sent", &s.w.admin).await;
    assert_eq!((told.len(), &told[0]["count"]), (1, &json!(1)));
    s.reports.end_sending(&s.w.services).await.unwrap();
    assert_eq!(s.told("reports.not_sent", &s.w.admin).await.len(), 1);
    s.managers_hold(None).await;
    s.goes_to("2026-03-16T05:00:00Z").await;
    assert_eq!(
        s.told("reports.sent", &manager).await.len(),
        1,
        "it reaches them again with their permission"
    );
    s.w.drop().await;
}

#[tokio::test]
async fn it_is_sent_no_more_once_whoever_arranged_it_may_not_read_it() {
    let s = sending().await;
    let manager = s.w.somebody("manager", s.w.campus).await;
    let made = to(Every::Week, &[&s.w.admin, &manager]);
    s.reports
        .arrange(&manager, (s.w.campus, LENT), &made)
        .await
        .unwrap();
    s.managers_hold(Some(Held::Deny)).await;
    s.goes_to("2026-03-09T05:00:00Z").await;
    assert_eq!(s.told("reports.sent", &s.w.admin).await.len(), 0);
    assert_eq!(s.told("reports.stopped", &manager).await.len(), 1);
    s.managers_hold(None).await;
    assert_eq!(s.reports.schedules(&manager, s.w.campus).await.unwrap(), []);
    s.w.drop().await;
}

#[tokio::test]
async fn it_goes_only_to_those_who_may_read_it_and_take_it_to_a_file() {
    let s = sending().await;
    let manager = s.w.somebody("manager", s.w.campus).await;
    let found = s
        .reports
        .readers(&s.w.admin, (s.w.campus, LENT), None)
        .await
        .unwrap();
    let found: Vec<_> = found.iter().map(|reader| reader.account).collect();
    assert!(found.contains(&who(&s.w.admin)) && found.contains(&who(&manager)));
    assert!(!found.contains(&who(&s.w.learner)));
    let refused = async |made: &Arrangement| s.arranged(LENT, made).await.unwrap_err();
    let learner = refused(&to(Every::Week, &[&manager, &s.w.learner])).await;
    assert_eq!(
        (learner.code(), learner.fields()[0].rule.as_str()),
        ("reports.schedule_invalid", "may_read")
    );
    let nobody = refused(&to(Every::Week, &[])).await;
    assert_eq!(nobody.fields()[0].rule, "required");
    let made = to(Every::Week, &[&manager]);
    for actor in [&s.w.learner, &Actor::Visitor(s.w.campus)] {
        let denied = s
            .reports
            .arrange(actor, (s.w.campus, LENT), &made)
            .await
            .unwrap_err();
        assert_eq!(denied.kind(), ErrorKind::PermissionDenied);
        let denied = s
            .reports
            .readers(actor, (s.w.campus, LENT), None)
            .await
            .unwrap_err();
        assert_eq!(denied.kind(), ErrorKind::PermissionDenied);
    }
    let seen_as = Actor::ViewAs(who(&s.w.admin), kampus_access::ViewAsId::generate());
    let denied = s
        .reports
        .arrange(&seen_as, (s.w.campus, LENT), &made)
        .await
        .unwrap_err();
    assert_eq!(denied.kind(), ErrorKind::PermissionDenied);
    s.w.drop().await;
}

#[tokio::test]
async fn whoever_arranged_it_changes_it_and_takes_it_away_and_nobody_else() {
    let s = sending().await;
    let manager = s.w.somebody("manager", s.w.campus).await;
    let there = s.arranged(LENT, &to(Every::Week, &[&s.w.admin])).await.unwrap();
    let place = (s.w.campus, there.id);
    let other = to(Every::Month, &[&manager]);
    let refused = s.reports.rearrange(&manager, place, &other).await.unwrap_err();
    assert_eq!(refused.code(), "reports.schedule_unknown");
    let refused = s.reports.stop_sending(&manager, place).await.unwrap_err();
    assert_eq!(refused.kind(), ErrorKind::NotFound);
    let changed = s.reports.rearrange(&s.w.admin, place, &other).await.unwrap();
    assert_eq!(
        (changed.id, changed.every, changed.next_at),
        (there.id, Every::Month, at("2026-04-01T04:00:00Z"))
    );
    assert_eq!(
        changed.people.iter().map(|one| one.account).collect::<Vec<_>>(),
        [who(&manager)]
    );
    s.reports.stop_sending(&s.w.admin, place).await.unwrap();
    assert_eq!(s.reports.schedules(&s.w.admin, s.w.campus).await.unwrap(), []);
    let gone = (s.w.campus, ScheduleId::generate());
    assert!(s.reports.stop_sending(&s.w.admin, gone).await.is_err());
    s.w.drop().await;
}

#[tokio::test]
async fn a_person_has_twenty_sent_at_most_and_they_leave_their_own_files_room() {
    let s = sending().await;
    let made = to(Every::Week, &[&s.w.admin]);
    for _ in 0..20 {
        s.arranged(LENT, &made).await.unwrap();
    }
    assert_eq!(
        s.arranged(LENT, &made).await.unwrap_err().code(),
        "reports.too_many_schedules"
    );
    s.clock.set(at("2026-03-09T05:00:00Z"));
    s.reports.begin_sending(&s.w.services).await.unwrap();
    let asked = s
        .reports
        .request_export(&s.w.admin, (s.w.campus, LENT), &ReportChoices::default())
        .await;
    assert!(!asked.unwrap().sent);
    s.w.drop().await;
}

#[tokio::test]
async fn what_a_person_has_sent_and_is_sent_is_exported_and_erased_with_them() {
    let s = sending().await;
    let manager = s.w.somebody("manager", s.w.campus).await;
    s.arranged(LENT, &to(Every::Week, &[&s.w.admin, &manager]))
        .await
        .unwrap();
    s.reports
        .arrange(&manager, (s.w.campus, LENT), &to(Every::Month, &[&s.w.admin]))
        .await
        .unwrap();
    let handler = &kampus_reports::privacy::HANDLERS[0];
    let run = |person: &Actor| PrivacyRun {
        category: handler.code,
        account: who(person).as_uuid(),
        services: &s.w.services,
        purge: false,
    };
    let told = (handler.export)(run(&manager)).await.unwrap();
    let arranged: Vec<_> = told["schedule"]
        .as_array()
        .unwrap()
        .iter()
        .map(|one| one["arranged"].clone())
        .collect();
    assert_eq!(arranged, [json!(false), json!(true)]);
    (handler.erase)(run(&manager)).await.unwrap();
    let told = (handler.export)(run(&manager)).await.unwrap();
    assert_eq!(told["schedule"], json!([]));
    let left = s.reports.schedules(&s.w.admin, s.w.campus).await.unwrap();
    assert_eq!((left.len(), left[0].people.len()), (1, 1));
    s.w.drop().await;
}
