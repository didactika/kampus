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
// -----------------------------------------------------------------------------//! Taking a course module out and bringing it in: what a teacher prepared comes back the same, with its files, and an
//! export of a newer version is refused.

use kampus_activities::{Exported, ExportedPeople, ModuleId, PeopleAfter, Target, Values};
use kampus_courses::{Place, SectionId};
use kampus_files::FileId;
use kampus_module::Identities;

use crate::lifecycle::notebook;
use crate::rules::{World, world};

impl World {
    /// Makes the files of an export here, as whoever restores a copy does, and tells which is which.
    async fn stored_again(&self, exported: &Exported) -> Identities {
        let mut identities = Identities::default();
        let mut tx = self.db.begin().await.unwrap();
        for file in &exported.files {
            let here = self
                .files
                .duplicate_in(&mut tx, FileId::from_uuid(file.id), self.course.campus)
                .await
                .unwrap();
            identities.insert(Identities::FILE, file.id, here.id.as_uuid());
        }
        tx.commit().await.unwrap();
        identities
    }

    /// Brings an export into a section.
    async fn bring(
        &self,
        section: SectionId,
        exported: &Exported,
        identities: &mut Identities,
    ) -> kampus_common::Result<kampus_activities::Module> {
        self.activities
            .import_module(
                &self.admin,
                (section, Place::Last),
                exported,
                identities,
                &self.services,
            )
            .await
    }

    /// Takes out what people did in a course module, part by part.
    async fn people_of(&self, id: ModuleId) -> Vec<ExportedPeople> {
        let mut parts: Vec<ExportedPeople> = Vec::new();
        loop {
            let after = parts.last().and_then(|part| part.next.clone());
            if !parts.is_empty() && after.is_none() {
                return parts;
            }
            let part = self
                .activities
                .export_people(&self.admin, id, after.as_ref(), &self.services)
                .await
                .unwrap();
            parts.push(part);
        }
    }

    /// Brings what people did into a course module.
    async fn bring_people(&self, id: ModuleId, parts: &[ExportedPeople], identities: &mut Identities) {
        for part in parts {
            self.activities
                .import_people(&self.admin, id, part, identities, &self.services)
                .await
                .unwrap();
        }
    }
}

#[tokio::test]
async fn what_is_taken_out_comes_back_the_same_with_files_of_its_own() {
    let w = world().await;
    let picture = w.upload_into("activities.content", b"a picture").await.id;
    let text = format!("<p>Hi</p><img src=\"kampus-file:{picture}\">");
    let made = w.add_notebook(notebook("Notes", &text)).await.unwrap();
    w.heard();
    let out = w
        .activities
        .export_module(&w.admin, made.id, &w.services)
        .await
        .unwrap();
    assert_eq!(out.files.len(), 1);
    assert_eq!(out.parts["notebook.notebook"].format, 2);
    let written = serde_json::to_string(&out).unwrap();
    let read: Exported = serde_json::from_str(&written).unwrap();
    assert_eq!(read, out, "it is kept as text");

    let mut identities = w.stored_again(&read).await;
    let back = w.bring(w.second.id, &read, &mut identities).await.unwrap();
    assert_eq!(
        w.heard(),
        ["created Notes", "imported 2 {\"pages\":3}"],
        "the type gets what it gave"
    );
    assert_eq!(
        identities.get(Identities::MODULE, made.id.as_uuid()),
        Some(back.id.as_uuid())
    );
    let here = kampus_common::text::content::files(back.settings["text"].as_str().unwrap());
    let here = FileId::from_uuid(here.into_iter().next().unwrap());
    assert_ne!(here, picture);
    w.files.file(&w.learner, here, &w.services).await.unwrap();

    let again = w
        .activities
        .export_module(&w.admin, back.id, &w.services)
        .await
        .unwrap();
    assert_eq!(
        (again.title, again.visibility, again.parts),
        (out.title, out.visibility, out.parts)
    );
    w.drop().await;
}

#[tokio::test]
async fn an_export_of_a_newer_version_is_refused_and_an_older_one_keeps_what_there_still_is() {
    let w = world().await;
    let made = w.add_notebook(notebook("Notes", "<p>Hi</p>")).await.unwrap();
    let out = w
        .activities
        .export_module(&w.admin, made.id, &w.services)
        .await
        .unwrap();
    let mut newer = out.clone();
    newer.contract += 1;
    let mut newer_part = out.clone();
    newer_part.parts.get_mut("notebook.notebook").unwrap().format = 3;
    for newer in [newer, newer_part] {
        let refused = w
            .bring(w.second.id, &newer, &mut Identities::default())
            .await
            .unwrap_err();
        assert_eq!(refused.code(), "activities.export_too_new");
    }
    let mut older = out;
    older.parts.get_mut("notebook.notebook").unwrap().format = 1;
    older.settings.insert("retired".to_owned(), serde_json::json!(1));
    older
        .settings
        .insert("lines".to_owned(), serde_json::json!("what it was once"));
    let back = w
        .bring(w.second.id, &older, &mut Identities::default())
        .await
        .unwrap();
    assert_eq!(back.settings["text"], "<p>Hi</p>");
    assert_eq!(back.settings["lines"], serde_json::json!([]));
    assert!(!back.settings.contains_key("retired"));
    w.drop().await;
}

#[tokio::test]
async fn exceptions_come_with_the_people_who_are_here() {
    let w = world().await;
    let quiz = w.add_quiz().await;
    let kampus_access::Actor::Principal(learner) = w.learner else {
        panic!("a person")
    };
    let more = Values {
        attempts: Some(5),
        ..Values::default()
    };
    w.activities
        .set_exception(&w.admin, quiz, Target::Person(learner), more, Some("Agreed"))
        .await
        .unwrap();
    let out = w
        .activities
        .export_module(&w.admin, quiz, &w.services)
        .await
        .unwrap();
    assert!(
        out.exceptions.is_empty(),
        "a person goes only with what people did"
    );
    let people = w.people_of(quiz).await;
    let mut nobody = Identities::default();
    let back = w.bring(w.second.id, &out, &mut nobody).await.unwrap();
    w.bring_people(back.id, &people, &mut nobody).await;
    assert_eq!(w.activities.exceptions(&w.admin, back.id).await.unwrap(), []);
    let mut here = Identities::default();
    here.insert(Identities::ACCOUNT, learner.as_uuid(), learner.as_uuid());
    let back = w.bring(w.second.id, &out, &mut here).await.unwrap();
    w.bring_people(back.id, &people, &mut here).await;
    let found = w.activities.exceptions(&w.admin, back.id).await.unwrap();
    assert_eq!(
        (found.len(), found[0].values, found[0].reason.as_deref()),
        (1, more, Some("Agreed"))
    );
    w.drop().await;
}

#[tokio::test]
async fn what_people_did_goes_by_parts_from_each_who_keeps_something_of_them() {
    let w = world().await;
    let made = w.add_notebook(notebook("Notes", "")).await.unwrap();
    let parts = w.people_of(made.id).await;
    let kept: Vec<(&str, u32)> = parts.iter().map(|p| (p.keeper.as_str(), p.format)).collect();
    assert_eq!(
        kept,
        [
            ("notebook.notebook", 2),
            ("notebook.notebook", 2),
            ("activities", 1)
        ],
        "those of the type first, and then those of the modules"
    );
    let back = w.add_notebook(notebook("Notes", "")).await.unwrap();
    w.heard();
    let mut identities = Identities::default();
    w.bring_people(back.id, &parts, &mut identities).await;
    assert_eq!(
        w.heard(),
        ["imported people {\"part\":1}", "imported people {\"part\":2}"]
    );
    let mut newer = parts[0].clone();
    newer.format = 3;
    let refused = w
        .activities
        .import_people(&w.admin, back.id, &newer, &mut identities, &w.services)
        .await
        .unwrap_err();
    assert_eq!(refused.code(), "activities.export_too_new");
    let mut gone = parts[0].clone();
    gone.keeper = "retired".to_owned();
    w.bring_people(back.id, &[gone], &mut identities).await;
    assert_eq!(w.heard(), [""; 0], "what nobody keeps any more is left out");
    let nowhere = PeopleAfter {
        keeper: "retired".to_owned(),
        after: None,
    };
    let refused = w
        .activities
        .export_people(&w.admin, made.id, Some(&nowhere), &w.services)
        .await
        .unwrap_err();
    assert_eq!(refused.code(), "activities.export_place_unknown");
    let refused = w
        .activities
        .export_people(&w.learner, made.id, None, &w.services)
        .await
        .unwrap_err();
    assert_eq!(refused.code(), "access.denied");
    let refused = w
        .activities
        .import_people(&w.learner, back.id, &parts[0], &mut identities, &w.services)
        .await
        .unwrap_err();
    assert_eq!(refused.code(), "access.denied");
    w.drop().await;
}

#[tokio::test]
async fn only_who_manages_a_course_module_takes_it_out_and_brings_it_in() {
    let w = world().await;
    let made = w.add_notebook(notebook("Notes", "")).await.unwrap();
    let refused = w
        .activities
        .export_module(&w.learner, made.id, &w.services)
        .await
        .unwrap_err();
    assert_eq!(refused.code(), "access.denied");
    let out = w
        .activities
        .export_module(&w.admin, made.id, &w.services)
        .await
        .unwrap();
    let refused = w
        .activities
        .import_module(
            &w.learner,
            (w.second.id, Place::Last),
            &out,
            &mut Identities::default(),
            &w.services,
        )
        .await
        .unwrap_err();
    assert_eq!(refused.code(), "access.denied");
    w.drop().await;
}
