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
// -----------------------------------------------------------------------------//! What a type does at each moment of the life of its course modules, in the transaction of the change, with a type of
//! these tests that writes down what it hears and can refuse.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use kampus_activities::{ModuleFields, ModuleId};
use kampus_common::Error;
use kampus_courses::{Place, Visibility};
use kampus_module::{
    ActivityFuture, ActivityKind, ActivitySetting, ActivityTypeDeclaration, CourseModuleHooks, Module,
    ModuleChange, ModuleCopy, ModuleExport, ModuleImport, ModuleReset, PeopleExport, PeopleHooks,
    PeoplePart, ValueKind, feature,
};
use serde_json::{Value, json};

use crate::rules::{World, world};

/// The type of these tests.
pub(crate) const NOTEBOOK: &str = "notebook.notebook";

/// The module that declares it.
pub(crate) static NOTEBOOK_MODULE: Module = Module {
    name: "notebook",
    activity_types: &[ActivityTypeDeclaration {
        code: NOTEBOOK,
        kind: ActivityKind::Activity,
        summary: "A notebook",
        icon: "book",
        features: &[feature::COPY],
        settings: &[
            ActivitySetting {
                key: "text",
                kind: ValueKind::Content { max: 10_000 },
            },
            ActivitySetting {
                key: "lines",
                kind: ValueKind::Rows {
                    max: 5,
                    fields: &[ActivitySetting {
                        key: "label",
                        kind: ValueKind::Text { max: 20, default: "" },
                    }],
                },
            },
        ],
        hooks: CourseModuleHooks {
            created: Some(|change| hear("created", change)),
            updated: Some(|change| hear("updated", change)),
            copied: Some(copied),
            reset: Some(reset),
            deleted: Some(|change| hear("deleted", change)),
            format: 2,
            export: Some(export),
            import: Some(import),
            people: Some(PeopleHooks {
                export: export_people,
                import: import_people,
            }),
        },
        ..ActivityTypeDeclaration::EMPTY
    }],
    ..Module::EMPTY
};

/// What the type of these tests heard, and the moment it refuses.
#[derive(Clone, Default)]
pub(crate) struct Diary(Arc<Mutex<(Vec<String>, Option<&'static str>)>>);

impl Diary {
    /// What it heard since the last time.
    pub(crate) fn heard(&self) -> Vec<String> {
        std::mem::take(&mut self.0.lock().unwrap().0)
    }

    /// Refuses a moment from now on, or none.
    fn refuse(&self, moment: Option<&'static str>) {
        self.0.lock().unwrap().1 = moment;
    }

    /// Writes down a moment, or refuses it.
    fn write(&self, moment: &str, of: &str) -> Result<(), Error> {
        let mut diary = self.0.lock().unwrap();
        if diary.1 == Some(moment) {
            return Err(Error::conflict("notebook.refused"));
        }
        diary.0.push(format!("{moment} {of}"));
        Ok(())
    }
}

/// Writes down a change.
fn hear<'c>(
    moment: &'static str,
    ModuleChange { title, services, .. }: ModuleChange<'c>,
) -> ActivityFuture<'c, ()> {
    Box::pin(async move { services.service::<Diary>()?.write(moment, title) })
}

/// Writes down a copy.
fn copied(ModuleCopy { source, copy, .. }: ModuleCopy<'_>) -> ActivityFuture<'_, ()> {
    Box::pin(async move {
        assert_ne!(source, copy.module);
        copy.services.service::<Diary>()?.write("copied", copy.title)
    })
}

/// Writes down a reset.
fn reset(
    ModuleReset {
        type_code, services, ..
    }: ModuleReset<'_>,
) -> ActivityFuture<'_, ()> {
    Box::pin(async move { services.service::<Diary>()?.write("reset", type_code) })
}

/// Gives what it keeps.
fn export(_: ModuleExport<'_>) -> ActivityFuture<'_, Value> {
    Box::pin(async move { Ok(json!({ "pages": 3 })) })
}

/// Gives what people wrote, in two parts.
fn export_people(PeopleExport { after, .. }: PeopleExport<'_>) -> ActivityFuture<'_, PeoplePart> {
    let part = after.map_or(1, |_| 2);
    Box::pin(async move {
        Ok(PeoplePart {
            data: json!({ "part": part }),
            next: (part == 1).then(|| json!("the second")),
        })
    })
}

/// Writes down a part of what people wrote.
fn import_people(ModuleImport { into, data, .. }: ModuleImport<'_>) -> ActivityFuture<'_, ()> {
    Box::pin(async move {
        let diary = into.services.service::<Diary>()?;
        diary.write("imported", &format!("people {data}"))
    })
}

/// Writes down what came.
fn import(
    ModuleImport {
        into, data, format, ..
    }: ModuleImport<'_>,
) -> ActivityFuture<'_, ()> {
    Box::pin(async move {
        let diary = into.services.service::<Diary>()?;
        diary.write("imported", &format!("{format} {data}"))
    })
}

/// The fields of a notebook.
pub(crate) fn notebook(title: &str, text: &str) -> ModuleFields {
    ModuleFields {
        title: title.to_owned(),
        on_course_page: true,
        visibility: Visibility::Shown,
        settings: BTreeMap::from([("text".to_owned(), json!(text))]),
    }
}

impl World {
    /// Adds a notebook to the first section.
    pub(crate) async fn add_notebook(
        &self,
        fields: ModuleFields,
    ) -> kampus_common::Result<kampus_activities::Module> {
        self.activities
            .create_module(
                &self.admin,
                self.first.id,
                NOTEBOOK,
                fields,
                Place::Last,
                &self.services,
            )
            .await
    }

    /// What the type heard since the last time.
    pub(crate) fn heard(&self) -> Vec<String> {
        self.services.service::<Diary>().unwrap().heard()
    }

    /// How many course modules the first section has.
    async fn count(&self) -> usize {
        self.activities
            .modules(&self.admin, self.first.id)
            .await
            .unwrap()
            .len()
    }
}

#[tokio::test]
async fn a_type_hears_of_each_moment_of_the_life_of_its_course_modules() {
    let w = world().await;
    let made = w.add_notebook(notebook("Field notes", "")).await.unwrap();
    w.activities
        .update_module(&w.admin, made.id, notebook("Lab notes", ""), None, &w.services)
        .await
        .unwrap();
    w.activities
        .copy_module(&w.admin, made.id, w.second.id, Place::Last, &w.services)
        .await
        .unwrap();
    w.activities
        .reset_module(&w.admin, made.id, &w.services)
        .await
        .unwrap();
    w.activities.delete_module(&w.admin, made.id).await.unwrap();
    assert_eq!(
        w.heard(),
        [
            "created Field notes",
            "updated Lab notes",
            "copied Lab notes",
            "reset notebook.notebook"
        ],
        "one in the recycle bin still has everything"
    );
    w.activities
        .empty_from_bin(&w.admin, made.id, &w.services)
        .await
        .unwrap();
    assert_eq!(w.heard(), ["deleted Lab notes"]);
    w.drop().await;
}

#[tokio::test]
async fn nothing_happens_when_the_type_cannot_do_its_part() {
    let w = world().await;
    let diary: Diary = w.services.service().unwrap();
    diary.refuse(Some("created"));
    let refused = w.add_notebook(notebook("Notes", "")).await.unwrap_err();
    assert_eq!(refused.code(), "notebook.refused");
    assert_eq!(
        w.count().await,
        0,
        "the course module is not left without its type's part"
    );

    diary.refuse(Some("updated"));
    let made = w.add_notebook(notebook("Notes", "")).await.unwrap();
    w.activities
        .update_module(&w.admin, made.id, notebook("Other", ""), None, &w.services)
        .await
        .unwrap_err();
    assert_eq!(
        w.activities.module(&w.admin, made.id).await.unwrap().title,
        "Notes"
    );

    diary.refuse(Some("copied"));
    w.activities
        .copy_module(&w.admin, made.id, w.first.id, Place::Last, &w.services)
        .await
        .unwrap_err();
    assert_eq!(w.count().await, 1);

    diary.refuse(Some("deleted"));
    w.activities.delete_module(&w.admin, made.id).await.unwrap();
    w.activities
        .empty_from_bin(&w.admin, made.id, &w.services)
        .await
        .unwrap_err();
    assert_eq!(w.activities.bin(&w.admin, w.course.id).await.unwrap().len(), 1);
    w.drop().await;
}

#[tokio::test]
async fn each_row_of_a_setting_keeps_the_identifier_it_was_given() {
    let w = world().await;
    let mut fields = notebook("Notes", "");
    fields.settings.insert(
        "lines".to_owned(),
        json!([{ "label": "One" }, { "label": "Two" }, {}]),
    );
    let made = w.add_notebook(fields.clone()).await.unwrap();
    let ids: Vec<&str> = made.settings["lines"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| row["id"].as_str().unwrap())
        .collect();
    assert_eq!(
        made.settings["lines"][2]["label"], "",
        "a field left out has its default"
    );
    fields.settings.insert(
        "lines".to_owned(),
        json!([{ "id": ids[1], "label": "Two" }, { "id": ids[1], "label": "Two again" }]),
    );
    let changed = w
        .activities
        .update_module(&w.admin, made.id, fields.clone(), None, &w.services)
        .await
        .unwrap();
    assert_eq!(changed.settings["lines"][0]["id"], ids[1]);
    assert_ne!(
        changed.settings["lines"][1]["id"], ids[1],
        "no two rows are the same one"
    );
    for wrong in [
        json!([{ "colour": "red" }]),
        json!([1]),
        json!([{}, {}, {}, {}, {}, {}]),
    ] {
        fields.settings.insert("lines".to_owned(), wrong);
        let refused = w
            .activities
            .update_module(&w.admin, made.id, fields.clone(), None, &w.services)
            .await
            .unwrap_err();
        assert_eq!(refused.code(), "activities.module_invalid");
    }
    w.drop().await;
}

#[tokio::test]
async fn only_who_manages_a_course_module_resets_or_copies_it_and_never_from_the_bin() {
    let w = world().await;
    let made = w.add_notebook(notebook("Notes", "")).await.unwrap();
    let refused = w
        .activities
        .reset_module(&w.learner, made.id, &w.services)
        .await
        .unwrap_err();
    assert_eq!(refused.code(), "access.denied");
    let refused = w
        .activities
        .copy_module(&w.learner, made.id, w.second.id, Place::Last, &w.services)
        .await
        .unwrap_err();
    assert_eq!(refused.code(), "access.denied");
    let unknown = w
        .activities
        .reset_module(&w.admin, ModuleId::generate(), &w.services)
        .await
        .unwrap_err();
    assert_eq!(unknown.code(), "activities.module_not_found");
    w.activities.delete_module(&w.admin, made.id).await.unwrap();
    let refused = w
        .activities
        .reset_module(&w.admin, made.id, &w.services)
        .await
        .unwrap_err();
    assert_eq!(refused.code(), "activities.module_in_bin");
    w.drop().await;
}
