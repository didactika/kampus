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
// @package   kampus-calendar
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! What a person sees across the calendars they follow: their own entries, and those of the campus, the
//! categories and the courses they take part in.

use std::collections::BTreeMap;

use kampus_access::ScopeKind;
use kampus_activities::ModuleFields;
use kampus_calendar::{EntryFields, ItemKind};
use kampus_common::{ErrorKind, Timestamp};
use kampus_courses::{CourseFields, Place, Visibility};
use serde_json::json;

use crate::world::world;

/// A moment from its text.
fn at(text: &str) -> Timestamp {
    Timestamp::parse_rfc3339(text).unwrap()
}

/// The fields of an entry of an hour on a day of June 2030.
fn on(title: &str, day: u8) -> EntryFields {
    EntryFields {
        title: title.to_owned(),
        description: None,
        starts_at: at(&format!("2030-06-{day:02}T09:00:00Z")),
        ends_at: at(&format!("2030-06-{day:02}T10:00:00Z")),
        time_zone: None,
        all_day: false,
        recurrence: None,
        group: None,
    }
}

#[tokio::test]
#[allow(clippy::too_many_lines, reason = "one scenario told from start to end")]
async fn a_person_sees_their_entries_and_those_of_the_calendars_they_follow_and_of_no_other() {
    let w = world().await;
    let from = at("2030-06-01T00:00:00Z");
    let to = at("2030-07-01T00:00:00Z");
    let other = w
        .courses
        .create_course(
            &w.admin,
            w.course.category,
            CourseFields {
                short_name: "CHE101".to_owned(),
                full_name: "Chemistry I".to_owned(),
                code: None,
                summary: None,
                layout: None,
                language_code: None,
                starts_at: None,
                ends_at: None,
                visibility: Visibility::Shown,
            },
            Place::Last,
        )
        .await
        .unwrap();
    let mine = w
        .calendar
        .create_entry(&w.lea, None, on("Dentist", 4))
        .await
        .unwrap();
    w.calendar
        .create_entry(&w.admin, Some(w.course.campus), on("Open day", 5))
        .await
        .unwrap();
    w.calendar
        .create_entry(&w.admin, Some(w.course.scope), on("Midterm", 6))
        .await
        .unwrap();
    w.calendar
        .create_entry(&w.admin, Some(other.scope), on("Lab", 7))
        .await
        .unwrap();
    w.calendar
        .create_entry(&w.max, None, on("Football", 8))
        .await
        .unwrap();
    let section = w.courses.sections(&w.admin, w.course.id).await.unwrap().remove(0);
    let quiz = w
        .activities
        .create_module(
            &w.admin,
            section.id,
            "quiz.quiz",
            ModuleFields {
                title: "Quiz 1".to_owned(),
                on_course_page: true,
                visibility: Visibility::Shown,
                settings: BTreeMap::from([("due_at".to_owned(), json!("2030-06-10T20:00:00Z"))]),
            },
            Place::Last,
        )
        .await
        .unwrap();

    let agenda = w.calendar.agenda(&w.lea, from, to).await.unwrap();
    let told: Vec<(ItemKind, &str)> = agenda.items.iter().map(|i| (i.kind, i.title.as_str())).collect();
    assert_eq!(
        told,
        [
            (ItemKind::Entry, "Dentist"),
            (ItemKind::Entry, "Midterm"),
            (ItemKind::Due, "Quiz 1"),
        ],
        "her own and her course in order; neither the campus, where she holds no role, nor another course or person"
    );
    assert_eq!(
        (agenda.items[0].entry, agenda.items[0].scope),
        (Some(mine.id), None)
    );
    assert_eq!(agenda.items[1].scope, Some(w.course.scope));
    assert_eq!(
        (agenda.items[2].course_module, agenda.items[2].scope),
        (Some(quiz.id), Some(w.course.scope))
    );
    let calendars: Vec<(ScopeKind, Option<&str>, bool)> = agenda
        .calendars
        .iter()
        .map(|c| (c.kind, c.name.as_deref(), c.manages))
        .collect();
    assert_eq!(calendars, [(ScopeKind::Course, Some("Physics I"), false),]);
    assert_eq!(agenda.calendars[0].course, Some(w.course.id));

    let teaching = w.calendar.agenda(&w.admin, from, to).await.unwrap();
    assert!(
        teaching.items.iter().any(|i| i.title == "Lab")
            && teaching.items.iter().all(|i| i.title != "Dentist"),
        "who made both courses follows both, and reads nobody's own entries"
    );
    assert!(teaching.items.iter().any(|i| i.title == "Open day"));
    let followed: Vec<(ScopeKind, Option<&str>)> = teaching
        .calendars
        .iter()
        .map(|c| (c.kind, c.name.as_deref()))
        .collect();
    assert_eq!(
        followed,
        [
            (ScopeKind::Campus, None),
            (ScopeKind::Category, Some("Science")),
            (ScopeKind::Course, Some("Chemistry I")),
            (ScopeKind::Course, Some("Physics I")),
        ],
        "the campus, then categories, then courses by name"
    );
    assert!(teaching.calendars.iter().all(|c| c.manages));

    let wide = w
        .calendar
        .agenda(&w.lea, from, at("2032-01-01T00:00:00Z"))
        .await
        .unwrap_err();
    assert_eq!(wide.kind(), ErrorKind::Validation);
    w.drop().await;
}
