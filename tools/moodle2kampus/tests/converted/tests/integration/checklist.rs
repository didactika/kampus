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

//! The converted checklist: what it keeps is made, copied, started again, taken out and brought in with its course
//! module.

use std::collections::BTreeMap;

use kampus_activities::{Activities, Module, ModuleFields, ModuleId};
use kampus_activity_checklist::{MODULE, module::NAME};
use kampus_courses::{Place, Visibility};
use kampus_module::Identities;
use serde_json::{Value, json};
use uuid::Uuid;

use crate::support::site::{Course, Person, Site, site};

/// The plugin, as a site takes it.
static CHECKLIST: kampus_module::Module = MODULE;

/// What there is to do in the checklist of these tests.
const ENTRIES: [&str; 2] = ["Read the guide", "Answer the survey"];

/// A course with a checklist that has two entries, the first one ticked by a learner.
struct Stage {
    /// The site.
    site: Site,
    /// Its activities.
    activities: Activities,
    /// The course.
    course: Course,
    /// The learner.
    learner: Person,
    /// The checklist.
    module: Module,
}

/// Makes it.
async fn stage() -> Stage {
    let site = site().await.with_plugin(&CHECKLIST).await;
    let course = site.course("CHK1").await;
    let learner = site.person("lea").await;
    let activities: Activities = site.context.service().unwrap();
    let module = activities
        .create_module(
            &site.administrator,
            course.section.parse().unwrap(),
            NAME,
            ModuleFields {
                title: "Before you start".to_owned(),
                on_course_page: true,
                visibility: Visibility::Shown,
                settings: BTreeMap::new(),
            },
            Place::Last,
            &site.context,
        )
        .await
        .unwrap();
    let schema = site.db.prefix().schema(NAME);
    let run = async |statement: String| {
        sqlx::raw_sql(sqlx::AssertSqlSafe(statement))
            .execute(site.db.pool())
            .await
            .unwrap();
    };
    run(format!(
        "update {schema}.checklist set introduction = '<p>Two things</p>' where course_module_id = '{}'",
        module.id
    ))
    .await;
    for (position, label) in ENTRIES.iter().enumerate() {
        run(format!(
            "insert into {schema}.entry (id, checklist_id, label, position)
             select '{}', id, '{label}', {position} from {schema}.checklist where course_module_id = '{}'",
            Uuid::now_v7(),
            module.id
        ))
        .await;
    }
    run(format!(
        "insert into {schema}.tick (id, entry_id, account_id) select '{}', id, '{}' from {schema}.entry where position = 0",
        Uuid::now_v7(),
        learner.id
    ))
    .await;
    Stage {
        site,
        activities,
        course,
        learner,
        module,
    }
}

impl Stage {
    /// What a checklist says: its row and its entries, each with how many ticked it.
    async fn checklist(&self, module: ModuleId) -> Value {
        let schema = self.site.db.prefix().schema(NAME);
        sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
            "select jsonb_build_object('name', c.name, 'introduction', c.introduction, 'course', c.course_id, 'entries',
                (select jsonb_agg(jsonb_build_array(e.label, (select count(*) from {schema}.tick t where t.entry_id = e.id))
                    order by e.position) from {schema}.entry e where e.checklist_id = c.id))
             from {schema}.checklist c where c.course_module_id = $1"
        )))
        .bind(module.as_uuid())
        .fetch_one(self.site.db.pool())
        .await
        .unwrap()
    }
}

/// What the checklist says in a course, with the ticks of its first entry.
fn expected(course: &Course, ticks: i64) -> Value {
    json!({
        "name": "Before you start",
        "introduction": "<p>Two things</p>",
        "course": course.id,
        "entries": [[ENTRIES[0], ticks], [ENTRIES[1], 0]],
    })
}

#[tokio::test]
async fn a_copy_has_its_entries_and_nobody_ticked_them() {
    let s = stage().await;
    assert_eq!(s.checklist(s.module.id).await, expected(&s.course, 1));
    let away = s.site.course("CHK2").await;
    let copy = s
        .activities
        .copy_module(
            &s.site.administrator,
            s.module.id,
            away.section.parse().unwrap(),
            Place::Last,
            &s.site.context,
        )
        .await
        .unwrap();
    assert_eq!(s.checklist(copy.id).await, expected(&away, 0));
    s.activities
        .reset_module(&s.site.administrator, s.module.id, &s.site.context)
        .await
        .unwrap();
    assert_eq!(s.checklist(s.module.id).await, expected(&s.course, 0));
    s.site.drop().await;
}

#[tokio::test]
async fn what_is_taken_out_is_brought_in_with_who_ticked_it_when_they_come() {
    let s = stage().await;
    let away = s.site.course("CHK2").await;
    for people in [false, true] {
        let exported = s
            .activities
            .export_module(&s.site.administrator, s.module.id, &s.site.context)
            .await
            .unwrap();
        let written = serde_json::to_string(&exported).unwrap();
        let mut identities = Identities::default();
        identities.insert(Identities::ACCOUNT, s.learner.id, s.learner.id);
        let brought = s
            .activities
            .import_module(
                &s.site.administrator,
                (away.section.parse().unwrap(), Place::Last),
                &serde_json::from_str(&written).unwrap(),
                &mut identities,
                &s.site.context,
            )
            .await
            .unwrap();
        let mut after = None;
        while people {
            let part = s
                .activities
                .export_people(
                    &s.site.administrator,
                    s.module.id,
                    after.as_ref(),
                    &s.site.context,
                )
                .await
                .unwrap();
            s.activities
                .import_people(
                    &s.site.administrator,
                    brought.id,
                    &part,
                    &mut identities,
                    &s.site.context,
                )
                .await
                .unwrap();
            after = part.next;
            if after.is_none() {
                break;
            }
        }
        assert_eq!(
            s.checklist(brought.id).await,
            expected(&away, i64::from(people)),
            "with people: {people}"
        );
    }
    s.site.drop().await;
}
