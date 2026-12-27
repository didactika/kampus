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

//! The files inside the texts of a question: who reads them, and when they go.

use kampus_common::text::content;
use kampus_questions::QuestionFields;
use uuid::Uuid;

use crate::world::{choice, world};

/// A multiple choice whose text has a file.
fn showing(file: Uuid) -> QuestionFields {
    choice(&format!(
        "<p>Look at it</p><p><a href=\"kampus-file:{file}\">The orbit</a></p>"
    ))
}

#[tokio::test]
async fn a_file_is_read_by_whoever_reads_the_bank_and_goes_with_the_last_version_that_names_it() {
    let w = world().await;
    let file = w.upload(&w.admin, w.course.scope, b"round and round").await;
    let made = w.add(w.course.scope, showing(file), None).await;
    assert!(content::files(&made.text).contains(&file));
    assert!(w.reads(&w.teacher, file).await);
    assert!(!w.reads(&w.learner, file).await);

    let id = made.listed.id;
    let without = w
        .questions
        .change_question(&w.teacher, (id, made.revision), choice("<p>Without it</p>"));
    without.await.unwrap();
    assert!(
        w.reads(&w.teacher, file).await,
        "the first version still names it"
    );
    let deleted = w
        .questions
        .delete_questions(&w.teacher, w.course.scope, &[id])
        .await
        .unwrap();
    assert_eq!((deleted.deleted, deleted.used.len()), (1, 0));
    assert!(!w.reads(&w.admin, file).await);
    assert_eq!(
        (w.count("question_version").await, w.count("version_file").await),
        (0, 0)
    );
    w.drop().await;
}

#[tokio::test]
async fn a_file_of_another_question_comes_as_a_copy_and_one_nobody_let_them_read_does_not() {
    let w = world().await;
    let file = w.upload(&w.admin, w.other.scope, b"round and round").await;
    let made = w.add(w.other.scope, showing(file), None).await;
    let mine = kampus_questions::NewQuestion {
        kind: made.listed.kind.clone(),
        folder: None,
        question: showing(file),
    };
    let error = w
        .questions
        .add_question(&w.teacher, w.course.scope, mine.clone())
        .await
        .unwrap_err();
    assert_eq!(
        (error.code(), error.fields()[0].field.as_str()),
        ("questions.file_unknown", "text")
    );
    let copy = w
        .questions
        .add_question(&w.admin, w.course.scope, mine)
        .await
        .unwrap();
    let copied = content::files(&copy.text).into_iter().next().unwrap();
    assert_ne!(copied, file);
    assert!(w.reads(&w.teacher, copied).await);
    let uploaded = w.upload(&w.admin, w.course.scope, b"not mine").await;
    let taken = kampus_questions::NewQuestion {
        kind: made.listed.kind,
        folder: None,
        question: showing(uploaded),
    };
    let error = w
        .questions
        .add_question(&w.teacher, w.course.scope, taken)
        .await
        .unwrap_err();
    assert_eq!(
        error.code(),
        "questions.file_unknown",
        "somebody else uploaded it"
    );
    w.drop().await;
}
