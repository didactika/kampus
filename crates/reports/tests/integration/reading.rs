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

//! Reading reports: which are offered to whom, what they are narrowed by, and whom they may tell of.

use kampus_access::{Actor, Value};
use kampus_common::{ErrorKind, PageRequest};
use kampus_courses::permissions::GROUPS_ACCESS_ALL;
use kampus_courses::{GroupFields, GroupVisibility};
use kampus_module::{ReportCell, ReportChoices, ReportPlace};
use uuid::Uuid;

use crate::world::{LENT, World, who, world};

impl World {
    /// The codes of the reports offered to somebody in the course, or in the campus.
    async fn codes(&self, actor: &Actor, course: bool) -> Vec<&'static str> {
        let scope = if course { self.course.scope } else { self.campus };
        match self.reports.offered(actor, scope).await {
            Ok(offered) => offered.reports.iter().map(|report| report.code).collect(),
            Err(error) => {
                assert_eq!(error.kind(), ErrorKind::PermissionDenied, "they read none");
                Vec::new()
            }
        }
    }

    /// Why some choices of the books lent are refused.
    async fn refused(&self, choices: ReportChoices) -> (String, String) {
        let error = self
            .reports
            .read(
                &self.admin,
                (self.campus, "library.lent"),
                &choices,
                &PageRequest::default(),
                &self.services,
            )
            .await
            .unwrap_err();
        assert_eq!(error.code(), "reports.choice_invalid");
        let field = &error.fields()[0];
        (field.field.clone(), field.rule.clone())
    }
}

#[tokio::test]
async fn the_reports_of_a_place_are_offered_to_whoever_may_read_them_there() {
    let w = world().await;
    let teacher = w.with_role("teacher").await;
    assert_eq!(
        w.codes(&w.admin, false).await,
        ["library.lent", "library.returned", "library.broken"]
    );
    assert_eq!(w.codes(&w.admin, true).await, ["library.readers"]);
    assert_eq!(w.codes(&teacher, true).await, ["library.readers"]);
    assert_eq!(w.codes(&w.learner, true).await, [""; 0]);
    assert_eq!(w.codes(&teacher, false).await, [""; 0]);

    let offered = w.reports.offered(&w.admin, w.campus).await.unwrap();
    assert!(offered.exports);
    let lent = &offered.reports[0];
    assert_eq!(
        (lent.text.as_str(), lent.place),
        ("library.report.lent", ReportPlace::Campus)
    );
    assert_eq!(
        (lent.columns.len(), lent.filters.len(), lent.writes_to),
        (7, 4, true)
    );

    let stranger = kampus_access::PrincipalId::generate();
    w.access.create_principal(stranger, w.campus).await.unwrap();
    let error = w
        .reports
        .offered(&Actor::Principal(stranger), w.course.scope)
        .await
        .unwrap_err();
    assert_eq!(error.kind(), ErrorKind::NotFound, "a course they do not enter");
    let error = w
        .reports
        .offered(&w.admin, kampus_access::ScopeId::generate())
        .await
        .unwrap_err();
    assert_eq!(error.code(), "reports.place_unknown");
    let platform = w.access.path_of(w.campus).await.unwrap()[0].id;
    let platform = if platform == w.campus {
        w.access.path_of(w.campus).await.unwrap()[1].id
    } else {
        platform
    };
    assert_eq!(
        w.reports.offered(&w.admin, platform).await.unwrap_err().code(),
        "reports.place_unknown"
    );
    w.drop().await;
}

#[tokio::test]
async fn a_report_is_read_a_page_at_a_time_with_the_permission_of_its_own() {
    let w = world().await;
    let read = async |actor: &Actor, code: &'static str, after: Option<&str>| {
        let page = PageRequest::new(Some(200), after).unwrap();
        w.reports
            .read(
                actor,
                (w.campus, code),
                &ReportChoices::default(),
                &page,
                &w.services,
            )
            .await
    };
    let first = read(&w.admin, "library.lent", None).await.unwrap();
    assert_eq!((first.rows.len(), first.total), (200, i64::try_from(LENT).ok()));
    let last = first.next.unwrap().encode();
    let second = read(&w.admin, "library.lent", Some(&last)).await.unwrap();
    let last = second.next.unwrap().encode();
    let third = read(&w.admin, "library.lent", Some(&last)).await.unwrap();
    assert_eq!((third.rows.len(), third.next), (50, None));

    let denied = read(&w.learner, "library.lent", None).await.unwrap_err();
    assert_eq!(denied.kind(), ErrorKind::PermissionDenied);
    let unknown = read(&w.admin, "library.readers", None).await.unwrap_err();
    assert_eq!(
        unknown.code(),
        "reports.report_unknown",
        "it is of another kind of place"
    );
    let broken = read(&w.admin, "library.broken", None).await.unwrap_err();
    assert_eq!(broken.code(), "reports.row_invalid");
    w.drop().await;
}

#[tokio::test]
async fn a_report_takes_only_what_it_may_be_narrowed_by() {
    let w = world().await;
    let made = ReportChoices::default;
    let day = |text: &str| Some(text.parse().unwrap());
    let cases = [
        (
            ReportChoices {
                search: Some("a".repeat(101)),
                ..made()
            },
            ("search", "too_long"),
        ),
        (
            ReportChoices {
                from: day("2026-03-02"),
                to: day("2026-03-01"),
                ..made()
            },
            ("to", "order"),
        ),
        (
            ReportChoices {
                days: Some(0),
                ..made()
            },
            ("days", "range"),
        ),
        (
            ReportChoices {
                days: Some(31),
                ..made()
            },
            ("days", "range"),
        ),
        (
            ReportChoices {
                show: Some("lost".to_owned()),
                ..made()
            },
            ("show", "one_of"),
        ),
        (
            ReportChoices {
                group: Some(Uuid::nil()),
                ..made()
            },
            ("group", "unknown"),
        ),
        (
            ReportChoices {
                activity: Some(Uuid::nil()),
                ..made()
            },
            ("activity", "unknown"),
        ),
    ];
    for (choices, (field, rule)) in cases {
        assert_eq!(w.refused(choices).await, (field.to_owned(), rule.to_owned()));
    }
    let error = w
        .reports
        .read(
            &w.admin,
            (w.course.scope, "library.readers"),
            &made(),
            &PageRequest::default(),
            &w.services,
        )
        .await
        .unwrap_err();
    assert_eq!(
        (error.fields()[0].field.as_str(), error.fields()[0].rule.as_str()),
        ("activity", "required")
    );
    w.drop().await;
}

#[tokio::test]
async fn a_report_of_a_course_is_told_whom_its_reader_may_look_at() {
    let w = world().await;
    let assistant = w.with_role("non_editing_teacher").await;
    let told = async |actor: &Actor, group: Option<Uuid>| {
        let choices = ReportChoices {
            group,
            activity: Some(Uuid::nil()),
            ..ReportChoices::default()
        };
        let read = w
            .reports
            .read(
                actor,
                (w.course.scope, "library.readers"),
                &choices,
                &PageRequest::default(),
                &w.services,
            )
            .await
            .unwrap();
        match &read.rows[0][0] {
            ReportCell::Text { text } => text.clone(),
            other => panic!("{other:?}"),
        }
    };
    assert_eq!(told(&assistant, None).await, "everybody");
    let red = w
        .courses
        .create_group(
            &w.admin,
            w.course.id,
            GroupFields {
                name: "Red".to_owned(),
                code: None,
                description: None,
                section: None,
                visibility: GroupVisibility::Everyone,
            },
        )
        .await
        .unwrap();
    w.courses
        .add_member(&w.admin, red.id, who(&w.learner))
        .await
        .unwrap();
    assert_eq!(told(&w.admin, Some(red.id.as_uuid())).await, "1");
    w.access
        .set_override(
            &w.admin,
            w.course.scope,
            w.role("non_editing_teacher").await,
            GROUPS_ACCESS_ALL,
            Some(Value::Deny),
        )
        .await
        .unwrap();
    w.services
        .service::<kampus_settings::Settings>()
        .unwrap()
        .set(
            &w.admin,
            "courses.group_mode",
            w.course.scope,
            serde_json::json!("separate"),
            false,
            None,
        )
        .await
        .unwrap();
    assert_eq!(
        told(&assistant, None).await,
        "0",
        "nobody of a group the assistant is not in"
    );
    w.drop().await;
}
