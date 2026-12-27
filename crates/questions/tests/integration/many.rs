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
// @package   kampus-questions
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later

//! What is done with several questions at once.

use kampus_common::ErrorKind;
use kampus_common::text::content;
use kampus_questions::{FolderFields, QuestionFilter, QuestionId, State};
use uuid::Uuid;

use crate::world::{choice, world};

#[tokio::test]
async fn questions_are_copied_to_another_bank_with_their_files_and_their_tags() {
    let w = world().await;
    let (from, to) = (w.category.scope, w.course.scope);
    let file = w.upload(&w.admin, from, b"round and round").await;
    let mut fields = choice(&format!(
        "<p>Look</p><p><a href=\"kampus-file:{file}\">The orbit</a></p>"
    ));
    fields.tags = vec!["orbits".to_owned()];
    let made = w.add(from, fields, None).await;
    let folder = FolderFields {
        name: "Taken".to_owned(),
        parent: None,
    };
    let folder = w.questions.add_folder(&w.teacher, to, folder).await.unwrap();
    let ids = [made.listed.id, QuestionId::generate()];
    let copied = w
        .questions
        .copy_questions(&w.teacher, (from, to), &ids, Some(folder.id))
        .await
        .unwrap();
    let [copy] = copied.copies.as_slice() else {
        panic!("one of them was there");
    };
    let copy = w.questions.question(&w.teacher, *copy, None).await.unwrap();
    assert_eq!(
        (copy.scope, copy.listed.folder, copy.listed.state),
        (to, Some(folder.id), State::Ready)
    );
    assert_eq!(
        (copy.listed.tags.as_slice(), &copy.definition),
        (&["orbits".to_owned()][..], &made.definition)
    );
    let theirs = content::files(&copy.text).into_iter().next().unwrap();
    assert_ne!(theirs, file);
    assert!(w.reads(&w.teacher, theirs).await);

    let back = w
        .questions
        .copy_questions(&w.teacher, (to, from), &[copy.listed.id], None)
        .await;
    assert_eq!(back.unwrap_err().kind(), ErrorKind::PermissionDenied);
    w.drop().await;
}

#[tokio::test]
async fn questions_are_moved_retired_and_brought_back() {
    let w = world().await;
    let scope = w.course.scope;
    let one = w.add(scope, choice("<p>One</p>"), None).await.listed.id;
    let other = w.add(w.other.scope, choice("<p>Other</p>"), None).await.listed.id;
    let folder = FolderFields {
        name: "Motion".to_owned(),
        parent: None,
    };
    let folder = w.questions.add_folder(&w.teacher, scope, folder).await.unwrap();
    w.questions
        .move_questions(&w.teacher, scope, &[one, other], Some(folder.id))
        .await
        .unwrap();
    assert_eq!(
        w.questions
            .question(&w.admin, one, None)
            .await
            .unwrap()
            .listed
            .folder,
        Some(folder.id)
    );
    assert_eq!(
        w.questions
            .question(&w.admin, other, None)
            .await
            .unwrap()
            .listed
            .folder,
        None
    );

    let retired = || QuestionFilter {
        state: Some(State::Retired),
        ..QuestionFilter::default()
    };
    w.questions
        .retire_questions(&w.teacher, scope, &[one], true)
        .await
        .unwrap();
    assert_eq!(w.names(&w.teacher, scope, retired()).await, ["One"]);
    w.questions
        .retire_questions(&w.teacher, scope, &[one], false)
        .await
        .unwrap();
    assert_eq!(w.names(&w.teacher, scope, retired()).await, [""; 0]);
    let none = w
        .questions
        .retire_questions(&w.teacher, scope, &[], true)
        .await
        .unwrap_err();
    assert_eq!(none.code(), "questions.selection_invalid");
    w.drop().await;
}

#[tokio::test]
async fn a_question_an_activity_asks_is_not_deleted_and_is_told() {
    let w = world().await;
    let scope = w.course.scope;
    let asked = w.add(scope, choice("<p>Asked</p>"), None).await.listed.id;
    let free = w.add(scope, choice("<p>Free</p>"), None).await.listed.id;
    w.asks(asked, Uuid::now_v7()).await;
    let deleted = w
        .questions
        .delete_questions(&w.teacher, scope, &[asked, free])
        .await
        .unwrap();
    assert_eq!((deleted.deleted, deleted.used), (1, vec![asked]));
    assert_eq!(
        w.questions
            .question(&w.teacher, asked, None)
            .await
            .unwrap()
            .listed
            .used,
        1
    );
    w.drop().await;
}
