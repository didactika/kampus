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

//! Who reads a bank and who writes in it, and its folders.

use kampus_common::ErrorKind;
use kampus_questions::{FolderFields, QuestionFilter};

use crate::world::{choice, world};

/// A folder to be written.
fn folder(name: &str, parent: Option<uuid::Uuid>) -> FolderFields {
    FolderFields {
        name: name.to_owned(),
        parent,
    }
}

#[tokio::test]
async fn whoever_prepares_a_course_reads_the_bank_of_its_category_and_writes_only_in_theirs() {
    let w = world().await;
    let (course, category) = (w.course.scope, w.category.scope);
    w.add(category, choice("<p>Who wrote the laws of motion?</p>"), None)
        .await;

    let own = w.questions.bank(&w.teacher, course).await.unwrap();
    assert!(own.place.may_manage);
    assert_eq!((own.place.name.as_str(), own.place.questions), ("Physics I", 0));
    let [above] = own.above.as_slice() else {
        panic!("one category is above it");
    };
    assert_eq!(
        (above.scope, above.questions, above.may_manage),
        (category, 1, false)
    );

    let shared = w.questions.bank(&w.teacher, category).await.unwrap();
    assert!(!shared.place.may_manage);
    let error = w
        .questions
        .add_folder(&w.teacher, category, folder("Mine", None))
        .await
        .unwrap_err();
    assert_eq!(error.kind(), ErrorKind::PermissionDenied);

    for (who, scope) in [
        (&w.teacher, w.other.scope),
        (&w.learner, course),
        (&w.learner, category),
    ] {
        let error = w.questions.bank(who, scope).await.unwrap_err();
        assert_eq!(error.code(), "questions.bank_not_found");
    }
    let error = w.questions.bank(&w.admin, w.campus).await.unwrap_err();
    assert_eq!(error.code(), "questions.bank_not_found", "a campus has no bank");
    w.drop().await;
}

#[tokio::test]
async fn a_question_is_read_only_by_whoever_reads_its_bank() {
    let w = world().await;
    let question = w
        .add(w.other.scope, choice("<p>Who found the orbits?</p>"), None)
        .await;
    for who in [&w.teacher, &w.learner] {
        let error = w
            .questions
            .question(who, question.listed.id, None)
            .await
            .unwrap_err();
        assert_eq!(error.code(), "questions.question_not_found");
        let error = w.questions.versions(who, question.listed.id).await.unwrap_err();
        assert_eq!(error.code(), "questions.question_not_found");
        let read = (question.listed.id, question.revision);
        let error = w
            .questions
            .change_question(who, read, choice("<p>Mine</p>"))
            .await
            .unwrap_err();
        assert_eq!(error.code(), "questions.question_not_found");
    }
    w.drop().await;
}

#[tokio::test]
async fn folders_go_in_folders_but_never_in_themselves_and_leave_what_they_had_above() {
    let w = world().await;
    let scope = w.course.scope;
    let motion = w
        .questions
        .add_folder(&w.teacher, scope, folder(" Motion ", None))
        .await
        .unwrap();
    let laws = w
        .questions
        .add_folder(&w.teacher, scope, folder("Laws", Some(motion.id)))
        .await
        .unwrap();
    assert_eq!(motion.name, "Motion");
    w.add(scope, choice("<p>In the laws</p>"), Some(laws.id)).await;
    w.add(scope, choice("<p>In none</p>"), None).await;

    let within = |id| QuestionFilter {
        folder: Some(id),
        ..QuestionFilter::default()
    };
    assert_eq!(
        w.names(&w.teacher, scope, within(motion.id)).await,
        ["In the laws"]
    );
    let loose = QuestionFilter {
        loose: true,
        ..QuestionFilter::default()
    };
    assert_eq!(w.names(&w.teacher, scope, loose).await, ["In none"]);

    let inside = w
        .questions
        .change_folder(&w.teacher, (scope, motion.id), folder("Motion", Some(laws.id)));
    assert_eq!(inside.await.unwrap_err().code(), "questions.folder_inside_itself");
    let nameless = w
        .questions
        .change_folder(&w.teacher, (scope, laws.id), folder("  ", None));
    assert_eq!(nameless.await.unwrap_err().code(), "questions.folder_invalid");
    let elsewhere = w
        .questions
        .add_folder(&w.admin, w.other.scope, folder("Mine", Some(motion.id)));
    assert_eq!(elsewhere.await.unwrap_err().code(), "questions.folder_not_found");

    w.questions
        .delete_folder(&w.teacher, scope, laws.id)
        .await
        .unwrap();
    let bank = w.questions.bank(&w.teacher, scope).await.unwrap();
    assert_eq!(bank.folders.len(), 1);
    assert_eq!((bank.folders[0].questions, bank.loose), (1, 1));
    w.drop().await;
}
