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

//! What a type keeps in tables of its own, on the whole platform: its row follows the course module, what teachers
//! prepared is in every copy, what people did goes when it starts again and only comes with the people, and nothing of
//! it stays when the course module goes.

use std::collections::BTreeMap;

use kampus_access::{Actor, PrincipalId};
use kampus_activities::{Activities, ContentPlace, Module as CourseModule, ModuleFields, ModuleId};
use kampus_activity::rows::{Follows, Holds, Instance, KeptColumn, KeptRows, KeptTable};
use kampus_activity::{
    ActivityKind, ActivitySetting, ActivityTypeDeclaration, CourseModuleHooks, Identities, PeopleHooks,
    ValueKind, feature,
};
use kampus_courses::{Place, Visibility};
use kampus_db::Step;
use kampus_db::schema::{Change, Column, ColumnDefault, ForeignKey, OnDelete, Table, Type};
use kampus_files::{FileId, Files};
use kampus_module::Module;
use serde_json::{Value, json};
use uuid::Uuid;

use crate::support::site::{Course, Site, site};

/// The name of the plugin.
const NAME: &str = "activity_board";

/// A foreign key.
const fn to(
    columns: &'static [&'static str],
    module: Option<&'static str>,
    table: &'static str,
    on_delete: OnDelete,
) -> ForeignKey {
    ForeignKey {
        columns,
        module,
        table,
        references: &["id"],
        on_delete,
    }
}

/// The board of each course module.
const BOARD: Table = Table {
    name: "board",
    columns: &[
        Column::new("id", Type::Uuid),
        Column::new("module_id", Type::Uuid),
        Column::new("course_id", Type::Uuid),
        Column::new("name", Type::Varchar(12)),
        Column::new("lanes", Type::Integer),
        Column::new("motto", Type::Text),
        Column::new("closes_at", Type::Timestamptz).nullable(),
        Column::new("written_by", Type::Uuid).nullable(),
        Column::new("updated_at", Type::Timestamptz).default(ColumnDefault::Now),
    ],
    primary_key: &["id"],
    unique: &[&["module_id"]],
    foreign_keys: &[
        to(
            &["module_id"],
            Some("activities"),
            "course_module",
            OnDelete::Cascade,
        ),
        to(&["course_id"], Some("courses"), "course", OnDelete::Cascade),
        to(&["written_by"], Some("identity"), "account", OnDelete::SetNull),
    ],
    ..Table::EMPTY
};

/// The cards of a board, some under another, each with the hint that is shown first.
const CARD: Table = Table {
    name: "card",
    columns: &[
        Column::new("id", Type::Uuid),
        Column::new("board_id", Type::Uuid),
        Column::new("parent_id", Type::Uuid).nullable(),
        Column::new("hint_id", Type::Uuid).nullable(),
        Column::new("weight", Type::Numeric(24, 6)),
    ],
    primary_key: &["id"],
    foreign_keys: &[
        to(&["board_id"], None, "board", OnDelete::Cascade),
        to(&["parent_id"], None, "card", OnDelete::SetNull),
    ],
    ..Table::EMPTY
};

/// The hints of a card.
const HINT: Table = Table {
    name: "hint",
    columns: &[
        Column::new("id", Type::Uuid),
        Column::new("card_id", Type::Uuid),
        Column::new("text", Type::Text),
    ],
    primary_key: &["id"],
    foreign_keys: &[to(&["card_id"], None, "card", OnDelete::Cascade)],
    ..Table::EMPTY
};

/// Who voted for a card.
const VOTE: Table = Table {
    name: "vote",
    columns: &[
        Column::new("id", Type::Uuid),
        Column::new("card_id", Type::Uuid),
        Column::new("account_id", Type::Uuid),
    ],
    primary_key: &["id"],
    foreign_keys: &[
        to(&["card_id"], None, "card", OnDelete::Cascade),
        to(&["account_id"], Some("identity"), "account", OnDelete::Cascade),
    ],
    ..Table::EMPTY
};

/// How its rows go with a course module.
const KEPT: KeptRows = KeptRows {
    plugin: NAME,
    tables: &[
        KeptTable {
            name: "board",
            by: "module_id",
            people: false,
            columns: &[
                KeptColumn::of("module_id", Holds::Known(Identities::MODULE)),
                KeptColumn::of("course_id", Holds::Course),
                KeptColumn::value("name"),
                KeptColumn::value("lanes"),
                KeptColumn::value("motto"),
                KeptColumn::value("closes_at").optional(),
                KeptColumn::of("written_by", Holds::Author).optional(),
                KeptColumn::value("updated_at"),
            ],
        },
        KeptTable {
            name: "card",
            by: "board_id",
            people: false,
            columns: &[
                KeptColumn::of("board_id", Holds::Row("board")),
                KeptColumn::of("parent_id", Holds::Row("card")).optional(),
                KeptColumn::of("hint_id", Holds::Row("hint")).optional(),
                KeptColumn::of("weight", Holds::Decimal),
            ],
        },
        KeptTable {
            name: "hint",
            by: "card_id",
            people: false,
            columns: &[
                KeptColumn::of("card_id", Holds::Row("card")),
                KeptColumn::of("text", Holds::Content("hint")),
            ],
        },
        KeptTable {
            name: "vote",
            by: "card_id",
            people: true,
            columns: &[
                KeptColumn::of("card_id", Holds::Row("card")),
                KeptColumn::of("account_id", Holds::Known(Identities::ACCOUNT)),
            ],
        },
    ],
    instance: Some(Instance {
        table: "board",
        follows: &[
            ("name", Follows::Title(12)),
            ("lanes", Follows::Setting("lanes")),
            ("closes_at", Follows::Instant("closes_at")),
            ("updated_at", Follows::Change),
        ],
        starts: &[("motto", "")],
    }),
};

/// The plugin.
static BOARDS: Module = Module {
    name: NAME,
    manifest: kampus_common::manifest!(),
    summary: "A board with cards",
    steps: &[Step {
        sequence: 1,
        name: "boards",
        revert: &[],
        action: None,
        changes: &[
            Change::CreateTable(BOARD),
            Change::CreateTable(CARD),
            Change::CreateTable(HINT),
            Change::CreateTable(VOTE),
            Change::AddForeignKey {
                table: "card",
                foreign_key: to(&["hint_id"], None, "hint", OnDelete::SetNull),
            },
        ],
    }],
    activity_types: &[ActivityTypeDeclaration {
        code: NAME,
        kind: ActivityKind::Activity,
        summary: "A board with cards",
        icon: "assignment",
        features: &[feature::COPY],
        settings: &[
            ActivitySetting {
                key: "lanes",
                kind: ValueKind::Integer {
                    min: 1,
                    max: 9,
                    default: 3,
                },
            },
            ActivitySetting {
                key: "closes_at",
                kind: ValueKind::Instant,
            },
        ],
        hooks: CourseModuleHooks {
            created: Some(|change| KEPT.created(change)),
            updated: Some(|change| KEPT.updated(change)),
            copied: Some(|copy| KEPT.copied(copy)),
            reset: Some(|reset| KEPT.reset(reset)),
            deleted: Some(|change| KEPT.deleted(change)),
            export: Some(|export| KEPT.export(export)),
            import: Some(|import| KEPT.import(import)),
            people: Some(PeopleHooks {
                export: |export| KEPT.export_people(export),
                import: |import| KEPT.import_people(import),
            }),
            ..CourseModuleHooks::NONE
        },
        ..ActivityTypeDeclaration::EMPTY
    }],
    ..Module::EMPTY
};

/// The fields of a board.
fn fields(title: &str, lanes: i64) -> ModuleFields {
    ModuleFields {
        title: title.to_owned(),
        on_course_page: true,
        visibility: Visibility::Shown,
        settings: BTreeMap::from([("lanes".to_owned(), json!(lanes))]),
    }
}

/// A site with the plugin, a course and a board in it.
struct Stage {
    /// The site.
    site: Site,
    /// Its activities.
    activities: Activities,
    /// The course.
    course: Course,
    /// The board.
    module: CourseModule,
}

/// Makes it.
async fn stage() -> Stage {
    let site = site().await.with_plugin(&BOARDS).await;
    let course = site.course("BRD1").await;
    let activities: Activities = site.context.service().unwrap();
    let module = activities
        .create_module(
            &site.administrator,
            course.section.parse().unwrap(),
            NAME,
            fields("Our first board", 4),
            Place::Last,
            &site.context,
        )
        .await
        .unwrap();
    Stage {
        site,
        activities,
        course,
        module,
    }
}

impl Stage {
    /// Runs a statement on the tables of the plugin, whose names start with `@`.
    async fn run(&self, statement: &str) {
        let schema = self.site.db.prefix().schema(NAME);
        sqlx::raw_sql(sqlx::AssertSqlSafe(statement.replace('@', &format!("{schema}."))))
            .execute(self.site.db.pool())
            .await
            .unwrap();
    }

    /// What a question on the tables of the plugin answers, as JSON.
    async fn asked(&self, question: &str) -> Value {
        let schema = self.site.db.prefix().schema(NAME);
        let question = question.replace('@', &format!("{schema}."));
        sqlx::query_scalar::<_, Option<Value>>(sqlx::AssertSqlSafe(format!(
            "select jsonb_agg(to_jsonb(q)) from ({question}) q"
        )))
        .fetch_one(self.site.db.pool())
        .await
        .unwrap()
        .unwrap_or_else(|| json!([]))
    }

    /// Prepares the board: a card under another, a hint shown first, and somebody who voted.
    async fn prepare(&self, voter: Uuid) {
        let [above, below, hint, vote] = [(); 4].map(|()| Uuid::now_v7());
        let module = self.module.id;
        self.run(&format!(
            "update @board set motto = 'Move on' where module_id = '{module}';
             insert into @card (id, board_id, weight)
                select '{above}', id, 123456789012345678.000001 from @board where module_id = '{module}';
             insert into @card (id, board_id, parent_id, weight)
                select '{below}', id, '{above}', 2 from @board where module_id = '{module}';
             insert into @hint (id, card_id, text) values ('{hint}', '{above}', 'Look twice');
             update @card set hint_id = '{hint}' where id = '{above}';
             insert into @vote (id, card_id, account_id) values ('{vote}', '{below}', '{voter}');"
        ))
        .await;
    }

    /// What a board says, by the names of what it holds.
    async fn board(&self, module: ModuleId) -> Value {
        self.asked(&format!(
            "select b.name, b.lanes, b.motto, c.weight::text as weight, h.text as hint, p.weight::text as under,
                (select count(*) from @vote v where v.card_id = c.id) as votes
             from @board b left join @card c on c.board_id = b.id left join @hint h on h.id = c.hint_id
             left join @card p on p.id = c.parent_id and p.board_id = b.id
             where b.module_id = '{module}' order by c.id"
        ))
        .await
    }

    /// Takes out what people did in the board and brings it into another, part by part; says how many parts of the
    /// plugin there were.
    async fn bring_people(&self, into: ModuleId, identities: &mut Identities) -> usize {
        let (admin, context) = (&self.site.administrator, &self.site.context);
        let mut after = None;
        let mut parts = 0;
        loop {
            let part = self
                .activities
                .export_people(admin, self.module.id, after.as_ref(), context)
                .await
                .unwrap();
            parts += usize::from(part.keeper == NAME);
            let written = serde_json::to_string(&part).unwrap();
            self.activities
                .import_people(
                    admin,
                    into,
                    &serde_json::from_str(&written).unwrap(),
                    identities,
                    context,
                )
                .await
                .unwrap();
            after = part.next;
            if after.is_none() {
                return parts;
            }
        }
    }

    /// Ends.
    async fn drop(self) {
        self.site.drop().await;
    }
}

/// The board as it was prepared, with some votes.
fn prepared(votes: i64) -> Value {
    json!([
        {
            "name": "Our first bo", "lanes": 4, "motto": "Move on", "weight": "123456789012345678.000001",
            "hint": "Look twice", "under": null, "votes": 0
        },
        {
            "name": "Our first bo", "lanes": 4, "motto": "Move on", "weight": "2.000000",
            "hint": null, "under": "123456789012345678.000001", "votes": votes
        },
    ])
}

#[tokio::test]
async fn the_row_of_a_course_module_is_made_with_it_and_follows_it() {
    let s = stage().await;
    let row = "select b.name, b.lanes, b.motto, b.updated_at > now() - interval '1 hour' as now, b.course_id from @board b";
    let expected = |name: &str, lanes: i64| json!([{ "name": name, "lanes": lanes, "motto": "", "now": true, "course_id": s.course.id }]);
    assert_eq!(s.asked(row).await, expected("Our first bo", 4));
    s.run("update @board set updated_at = '2020-01-01'").await;
    s.activities
        .update_module(
            &s.site.administrator,
            s.module.id,
            fields("Renamed", 7),
            None,
            &s.site.context,
        )
        .await
        .unwrap();
    assert_eq!(s.asked(row).await, expected("Renamed", 7));
    s.drop().await;
}

#[tokio::test]
async fn the_row_of_a_course_module_has_its_date_while_it_has_one() {
    let s = stage().await;
    let row = "select extract(epoch from b.closes_at)::bigint as closes from @board b";
    assert_eq!(s.asked(row).await, json!([{ "closes": null }]));
    for (closes, expected) in [("2030-01-01T10:00:00Z", json!(1_893_492_000)), ("", Value::Null)] {
        let mut change = fields("Our first board", 4);
        change.settings.insert("closes_at".to_owned(), json!(closes));
        s.activities
            .update_module(&s.site.administrator, s.module.id, change, None, &s.site.context)
            .await
            .unwrap();
        assert_eq!(s.asked(row).await, json!([{ "closes": expected }]));
    }
    s.drop().await;
}

#[tokio::test]
async fn a_copy_has_what_teachers_prepared_and_it_starts_again_without_what_people_did() {
    let s = stage().await;
    let voter = s.site.person("ana").await;
    s.prepare(voter.id).await;
    assert_eq!(s.board(s.module.id).await, prepared(1));
    let admin = &s.site.administrator;
    let section = s.course.section.parse().unwrap();
    let copy = s
        .activities
        .copy_module(admin, s.module.id, section, Place::Last, &s.site.context)
        .await
        .unwrap();
    assert_eq!(s.board(copy.id).await, prepared(0));
    assert_eq!(
        s.board(s.module.id).await,
        prepared(1),
        "the first one is as it was"
    );
    s.activities
        .reset_module(admin, s.module.id, &s.site.context)
        .await
        .unwrap();
    assert_eq!(s.board(s.module.id).await, prepared(0));
    s.activities.delete_module(admin, s.module.id).await.unwrap();
    s.activities
        .empty_from_bin(admin, s.module.id, &s.site.context)
        .await
        .unwrap();
    assert_eq!(
        s.asked("select (select count(*) from @board) as boards, (select count(*) from @card) as cards")
            .await,
        json!([{ "boards": 1, "cards": 2 }]),
        "only the copy stays"
    );
    s.drop().await;
}

#[tokio::test]
async fn an_export_brings_what_people_did_only_with_the_people() {
    let s = stage().await;
    let voter = s.site.person("ana").await;
    s.prepare(voter.id).await;
    let away = s.site.course("BRD2").await;
    for (people, came, votes) in [(false, true, 0), (true, true, 1), (true, false, 0)] {
        let exported = s
            .activities
            .export_module(&s.site.administrator, s.module.id, &s.site.context)
            .await
            .unwrap();
        let written = serde_json::to_string(&exported).unwrap();
        let mut identities = Identities::default();
        if came {
            identities.insert(Identities::ACCOUNT, voter.id, voter.id);
        }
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
        if people {
            s.bring_people(brought.id, &mut identities).await;
        }
        assert_eq!(
            s.board(brought.id).await,
            prepared(votes),
            "with people: {people}, who came: {came}"
        );
        let course = format!("select course_id from @board where module_id = '{}'", brought.id);
        assert_eq!(s.asked(&course).await, json!([{ "course_id": away.id }]));
    }
    s.drop().await;
}

#[tokio::test]
async fn what_many_people_did_goes_in_several_parts() {
    let s = stage().await;
    let voter = s.site.person("ana").await;
    s.prepare(voter.id).await;
    s.run(&format!(
        "insert into @vote (id, card_id, account_id)
            select gen_random_uuid(), card_id, '{}' from @vote, generate_series(1, 4100)",
        voter.id
    ))
    .await;
    let admin = &s.site.administrator;
    let exported = s
        .activities
        .export_module(admin, s.module.id, &s.site.context)
        .await
        .unwrap();
    let mut identities = Identities::default();
    identities.insert(Identities::ACCOUNT, voter.id, voter.id);
    let place = (s.course.section.parse().unwrap(), Place::Last);
    let brought = s
        .activities
        .import_module(admin, place, &exported, &mut identities, &s.site.context)
        .await
        .unwrap();
    assert_eq!(s.bring_people(brought.id, &mut identities).await, 3);
    assert_eq!(s.board(brought.id).await, prepared(4101));
    s.drop().await;
}

#[tokio::test]
async fn the_texts_of_the_rows_go_with_files_of_their_own() {
    let s = stage().await;
    let reader = s.site.person("ana").await;
    s.prepare(reader.id).await;
    s.site.enrol(&s.course, "learner", &[&reader]).await;
    let (admin, context) = (&s.site.administrator, &s.site.context);
    let picture = s
        .site
        .upload(
            &s.site.admin,
            "activities.content",
            &s.course.scope,
            "map.txt",
            b"a map",
        )
        .await;
    let hint = s.asked("select id from @hint").await[0]["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let mut tx = s.site.db.begin().await.unwrap();
    let place = ContentPlace {
        module: s.module.id,
        place: &format!("hint:{hint}"),
    };
    let text = format!("<p>Look at this</p><img src=\"kampus-file:{picture}\">");
    let text = s
        .activities
        .keep_content_in(&mut tx, place, &text, admin, context)
        .await
        .unwrap();
    tx.commit().await.unwrap();
    s.run(&format!("update @hint set text = '{text}' where id = '{hint}'"))
        .await;

    let files = context.service::<Files>().unwrap();
    let place = (s.course.section.parse().unwrap(), Place::Last);
    let copy = s
        .activities
        .copy_module(admin, s.module.id, place.0, place.1, context)
        .await
        .unwrap();
    let exported = s
        .activities
        .export_module(admin, s.module.id, context)
        .await
        .unwrap();
    let mut identities = Identities::default();
    let mut tx = s.site.db.begin().await.unwrap();
    for file in &exported.files {
        let scope = s.course.scope.parse().unwrap();
        let brought = files
            .duplicate_in(&mut tx, FileId::from_uuid(file.id), scope)
            .await
            .unwrap();
        identities.insert(Identities::FILE, file.id, brought.id.as_uuid());
    }
    tx.commit().await.unwrap();
    let brought = s
        .activities
        .import_module(admin, place, &exported, &mut identities, context)
        .await
        .unwrap();
    let mut named = vec![picture.parse::<Uuid>().unwrap()];
    for module in [copy.id, brought.id] {
        let kept = s
            .asked(&format!(
                "select h.text from @hint h join @card c on c.id = h.card_id join @board b on b.id = c.board_id
                 where b.module_id = '{module}'"
            ))
            .await;
        let kept = kampus_common::text::content::files(kept[0]["text"].as_str().unwrap());
        assert_eq!(kept.len(), 1);
        named.extend(kept);
    }
    let learner = Actor::Principal(PrincipalId::from_uuid(reader.id));
    for file in &named {
        files
            .file(&learner, FileId::from_uuid(*file), context)
            .await
            .unwrap();
    }
    named.sort_unstable();
    named.dedup();
    assert_eq!(named.len(), 3, "each has a file of its own");
    s.drop().await;
}
