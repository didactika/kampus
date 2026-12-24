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
// -----------------------------------------------------------------------------//! What teachers write with files inside: the files belong to the course module, are read by whoever opens it, go with its
//! copy, and leave with the text that names them.

use kampus_activities::{ContentPlace, ModuleId};
use kampus_courses::Place;
use kampus_files::FileId;

use crate::lifecycle::notebook;
use crate::rules::{World, world};

/// A text with a picture.
fn with_picture(file: FileId) -> String {
    format!("<p>The cell</p><img src=\"kampus-file:{file}\" alt=\"A cell\">")
}

impl World {
    /// Whether the learner reads a file.
    async fn reads(&self, file: FileId) -> bool {
        self.files.file(&self.learner, file, &self.services).await.is_ok()
    }

    /// Uploads a picture for a text.
    async fn picture(&self) -> FileId {
        self.upload_into("activities.content", b"a picture").await.id
    }

    /// The text of a notebook.
    async fn text(&self, id: ModuleId) -> String {
        let read = self.activities.module(&self.admin, id).await.unwrap();
        read.settings["text"].as_str().unwrap().to_owned()
    }
}

#[tokio::test]
async fn the_files_of_a_text_are_read_by_who_opens_it_and_leave_with_it() {
    let w = world().await;
    let picture = w.picture().await;
    assert!(!w.reads(picture).await, "it is nobody's yet");
    let made = w
        .add_notebook(notebook("Notes", &with_picture(picture)))
        .await
        .unwrap();
    assert!(w.reads(picture).await);

    let mut hidden = notebook("Notes", &with_picture(picture));
    hidden.visibility = kampus_courses::Visibility::Hidden;
    w.activities
        .update_module(&w.admin, made.id, hidden, None, &w.services)
        .await
        .unwrap();
    assert!(!w.reads(picture).await, "a hidden text hides its files");

    let other = w.picture().await;
    w.activities
        .update_module(
            &w.admin,
            made.id,
            notebook("Notes", &with_picture(other)),
            None,
            &w.services,
        )
        .await
        .unwrap();
    assert!(w.reads(other).await);
    let gone = w.files.file(&w.admin, picture, &w.services).await.unwrap_err();
    assert_eq!(gone.code(), "files.file_not_found");

    w.activities.delete_module(&w.admin, made.id).await.unwrap();
    w.activities
        .empty_from_bin(&w.admin, made.id, &w.services)
        .await
        .unwrap();
    let gone = w.files.file(&w.admin, other, &w.services).await.unwrap_err();
    assert_eq!(gone.code(), "files.file_not_found");
    w.drop().await;
}

#[tokio::test]
async fn a_copy_and_a_text_pasted_elsewhere_have_files_of_their_own() {
    let w = world().await;
    let picture = w.picture().await;
    let made = w
        .add_notebook(notebook("Notes", &with_picture(picture)))
        .await
        .unwrap();
    let copy = w
        .activities
        .copy_module(&w.admin, made.id, w.second.id, Place::Last, &w.services)
        .await
        .unwrap();
    let pasted = w
        .add_notebook(notebook("Pasted", &w.text(made.id).await))
        .await
        .unwrap();
    for text in [w.text(copy.id).await, w.text(pasted.id).await] {
        let named = kampus_common::text::content::files(&text);
        assert_eq!(named.len(), 1);
        let file = named.into_iter().map(FileId::from_uuid).next().unwrap();
        assert_ne!(file, picture);
        assert!(w.reads(file).await);
    }
    w.drop().await;
}

#[tokio::test]
async fn a_text_never_names_a_file_its_writer_may_not_put_there() {
    let w = world().await;
    let unknown = FileId::generate();
    let of_a_material = w.upload_into("activities.material", b"another area").await.id;
    for file in [unknown, of_a_material] {
        let refused = w
            .add_notebook(notebook("Notes", &with_picture(file)))
            .await
            .unwrap_err();
        assert_eq!(refused.code(), "activities.content_file_unknown");
    }
    let script =
        "<script>alert(1)</script><p onclick=\"x()\">Hi</p><img src=\"https://example.org/spy.png\">";
    let made = w.add_notebook(notebook("Notes", script)).await.unwrap();
    assert_eq!(w.text(made.id).await, "<p>Hi</p><img>");
    w.drop().await;
}

#[tokio::test]
async fn a_type_keeps_texts_of_its_own_in_places_of_the_course_module() {
    let w = world().await;
    let made = w.add_notebook(notebook("Notes", "")).await.unwrap();
    let picture = w.picture().await;
    let mut tx = w.db.begin().await.unwrap();
    let at = ContentPlace {
        module: made.id,
        place: "question:1",
    };
    let kept = w
        .activities
        .keep_content_in(&mut tx, at, &with_picture(picture), &w.admin, &w.services)
        .await
        .unwrap();
    tx.commit().await.unwrap();
    assert!(kept.contains(&picture.to_string()));
    assert!(w.reads(picture).await);
    w.activities
        .update_module(
            &w.admin,
            made.id,
            notebook("Notes", "<p>None</p>"),
            None,
            &w.services,
        )
        .await
        .unwrap();
    assert!(w.reads(picture).await, "a text of another place is left as it is");
    let mut tx = w.db.begin().await.unwrap();
    w.activities
        .keep_content_in(&mut tx, at, "", &w.admin, &w.services)
        .await
        .unwrap();
    tx.commit().await.unwrap();
    assert!(!w.reads(picture).await);
    w.drop().await;
}
