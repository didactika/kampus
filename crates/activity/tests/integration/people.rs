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
// @package   kampus-activity
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The paged list of the people of an activity: those who are to take part and those who did, for whoever may look at
//! them.

use std::collections::BTreeMap;

use kampus_access::{Actor, PrincipalId};
use kampus_activities::{Activities, ModuleFields, Opened};
use kampus_activity::people::{Asked, Participants, Roster};
use kampus_activity::{ActivityKind, ActivityTypeDeclaration, feature};
use kampus_common::PageRequest;
use kampus_courses::{Place, Visibility};
use kampus_module::Module;
use uuid::Uuid;

use crate::support::site::{Course, Person, Site, site};

/// The name of the plugin.
const NAME: &str = "activity_roll";

/// The plugin.
static ROLL: Module = Module {
    name: NAME,
    manifest: kampus_common::manifest!(),
    summary: "A roll",
    activity_types: &[ActivityTypeDeclaration {
        code: NAME,
        kind: ActivityKind::Activity,
        summary: "A roll",
        icon: "assignment",
        features: &[feature::GROUPS],
        ..ActivityTypeDeclaration::EMPTY
    }],
    ..Module::EMPTY
};

/// Who looks at people and who is expected, with permissions of the core.
const ROSTER: Roster = Roster {
    review: "progress.view_all",
    take_part: "progress.tracked",
};

/// Somebody who is signed in.
fn actor(person: &Person) -> Actor {
    Actor::Principal(PrincipalId::from_uuid(person.id))
}

/// Asks for a page of people.
async fn page(
    site: &Site,
    (who, opened): (&Actor, &Opened),
    did: &[Uuid],
    asked: &Asked,
    request: (Option<u32>, Option<&str>),
) -> kampus_common::Result<Participants> {
    let request = PageRequest::new(request.0, request.1).unwrap();
    ROSTER
        .page(who, (opened, did), asked, &request, &site.context)
        .await
}

/// The names of a page.
fn names(page: &Participants) -> Vec<&str> {
    page.people.iter().map(|p| p.name.as_str()).collect()
}

/// A roll in a course with three learners and a teacher who does not edit, in two groups.
struct World {
    /// The site.
    site: Site,
    /// The course.
    course: Course,
    /// The learners Ana, Bea and Carl; Dora, who is not in the course; and Tess, who teaches it.
    people: [Person; 5],
    /// The group of Ana and Tess, and that of Bea.
    groups: [String; 2],
    /// The roll, as the administrator opens it.
    opened: Opened,
}

/// Makes it.
async fn world() -> World {
    let s = site().await.with_plugin(&ROLL).await;
    let course = s.course("ROL1").await;
    let mut people = Vec::new();
    for name in ["ana", "bea", "carl", "dora", "tess"] {
        people.push(s.person(name).await);
    }
    let [ana, bea, carl, dora, tess] = people.try_into().unwrap();
    s.enrol(&course, "learner", &[&ana, &bea, &carl]).await;
    s.enrol(&course, "non_editing_teacher", &[&tess]).await;
    let red = s.group(&course, "Red", &[&ana, &tess]).await;
    let blue = s.group(&course, "Blue", &[&bea]).await;
    let activities = s.context.service::<Activities>().unwrap();
    let module = activities
        .create_module(
            &s.administrator,
            course.section.parse().unwrap(),
            NAME,
            ModuleFields {
                title: "Roll".to_owned(),
                on_course_page: true,
                visibility: Visibility::Shown,
                settings: BTreeMap::new(),
            },
            Place::Last,
            &s.context,
        )
        .await
        .unwrap();
    let opened = activities
        .opened(&s.administrator, module.id, NAME, &s.context)
        .await
        .unwrap();
    World {
        site: s,
        course,
        people: [ana, bea, carl, dora, tess],
        groups: [red, blue],
        opened,
    }
}

#[tokio::test]
async fn the_people_of_an_activity_are_found_by_name_group_and_whether_they_took_part() {
    let World {
        site: s,
        people: [ana, bea, carl, dora, _],
        groups: [_, blue],
        opened,
        ..
    } = world().await;
    let admin = (&s.administrator, &opened);
    let did = [ana.id, dora.id];

    let first = page(&s, admin, &did, &Asked::default(), (Some(3), None))
        .await
        .unwrap();
    assert_eq!(names(&first), ["ana", "bea", "carl"]);
    assert_eq!((first.total, first.expected, first.took_part), (4, 3, 1));
    let next = first.next.unwrap().encode();
    let last = page(&s, admin, &did, &Asked::default(), (Some(3), Some(&next)))
        .await
        .unwrap();
    assert_eq!(names(&last), ["dora"]);
    assert!(last.next.is_none());
    assert_eq!(
        (last.people[0].active, last.people[0].took_part),
        (false, true),
        "what somebody who is not there did stays"
    );
    for (asked, found) in [
        (
            Asked {
                took_part: Some(true),
                ..Asked::default()
            },
            vec!["ana", "dora"],
        ),
        (
            Asked {
                took_part: Some(false),
                ..Asked::default()
            },
            vec!["bea", "carl"],
        ),
        (
            Asked {
                search: Some("BE".to_owned()),
                ..Asked::default()
            },
            vec!["bea"],
        ),
        (
            Asked {
                group: Some(blue.parse().unwrap()),
                ..Asked::default()
            },
            vec!["bea"],
        ),
    ] {
        let answer = page(&s, admin, &did, &asked, (None, None)).await.unwrap();
        assert_eq!(names(&answer), found, "{asked:?}");
    }
    let missing = ROSTER.missing(&opened, &did, &s.context).await.unwrap();
    let mut missing: Vec<Uuid> = missing.iter().map(PrincipalId::as_uuid).collect();
    missing.sort_unstable();
    let mut expected = vec![bea.id, carl.id];
    expected.sort_unstable();
    assert_eq!(missing, expected);

    let refused = page(&s, (&actor(&ana), &opened), &did, &Asked::default(), (None, None))
        .await
        .unwrap_err();
    assert_eq!(refused.code(), "access.denied");
    s.drop().await;
}

#[tokio::test]
async fn in_separate_groups_somebody_finds_the_people_of_their_own() {
    let World {
        site: s,
        course,
        people: [ana, _, _, dora, tess],
        groups: [red, blue],
        opened,
    } = world().await;
    let did = [ana.id, dora.id];
    s.work_apart(&course).await;
    s.role_value(
        &course,
        "non_editing_teacher",
        "courses.groups.access_all",
        "deny",
    )
    .await;
    let teacher = actor(&tess);
    let own = page(&s, (&teacher, &opened), &did, &Asked::default(), (None, None))
        .await
        .unwrap();
    assert_eq!(names(&own), ["ana"], "the people of their groups");
    assert_eq!((own.total, own.expected, own.took_part), (1, 1, 1));
    for (group, allowed) in [(red, true), (blue, false)] {
        let asked = Asked {
            group: Some(group.parse().unwrap()),
            ..Asked::default()
        };
        let answer = page(&s, (&teacher, &opened), &did, &asked, (None, None)).await;
        assert_eq!(answer.is_ok(), allowed, "{answer:?}");
    }
    s.drop().await;
}
