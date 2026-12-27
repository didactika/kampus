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

//! Writing a question: its versions, what is refused, how it is found, and trying it without keeping anything.

use kampus_common::{ErrorKind, PageRequest};
use kampus_question::{Answer, Asks, Given};
use kampus_questions::{NewQuestion, QuestionFilter, Standing, State, Trial};
use serde_json::json;

use crate::world::{choice, world};

#[tokio::test]
async fn a_draft_is_written_over_and_a_ready_question_gets_another_version() {
    let w = world().await;
    let draft = kampus_questions::QuestionFields {
        ready: false,
        ..choice("<p>First words</p>")
    };
    let made = w.add(w.course.scope, draft.clone(), None).await;
    assert_eq!(
        (made.listed.state, made.number, made.listed.changing),
        (State::Draft, 1, false)
    );
    let id = made.listed.id;

    let ready = w
        .questions
        .change_question(&w.teacher, (id, made.revision), choice("<p>Second words</p>"));
    let ready = ready.await.unwrap();
    assert_eq!(
        (ready.listed.state, ready.number),
        (State::Ready, 1),
        "the draft was written over"
    );

    let mut again = draft;
    again.text = "<p>Third words</p>".to_owned();
    let changing = w
        .questions
        .change_question(&w.teacher, (id, ready.revision), again)
        .await
        .unwrap();
    assert_eq!(
        (changing.listed.state, changing.number, changing.listed.changing),
        (State::Ready, 2, true)
    );
    let asked = w.questions.question(&w.teacher, id, Some(1)).await.unwrap();
    assert_eq!(
        (asked.text.as_str(), asked.standing),
        ("<p>Second words</p>", Standing::Ready)
    );
    assert_eq!(asked.listed.name, "Second words");

    let versions = w.questions.versions(&w.teacher, id).await.unwrap();
    assert_eq!(
        versions
            .iter()
            .map(|v| (v.number, v.standing))
            .collect::<Vec<_>>(),
        [(2, Standing::Draft), (1, Standing::Ready),]
    );
    let late = w
        .questions
        .change_question(&w.teacher, (id, ready.revision), choice("<p>Late</p>"))
        .await;
    assert_eq!(late.unwrap_err().kind(), ErrorKind::PreconditionFailed);
    w.drop().await;
}

#[tokio::test]
async fn what_is_wrong_is_told_by_its_field_and_nothing_is_kept() {
    let w = world().await;
    let add = |kind: &str, question| NewQuestion {
        kind: kind.to_owned(),
        folder: None,
        question,
    };
    let kind = "question_multiple_choice";
    let mut worth_nothing = choice("<p>Words</p>");
    worth_nothing.mark = "0".parse().unwrap();
    let mut without_right = choice("<p>Words</p>");
    without_right.definition["options"][0]["part"] = json!("0");
    for (new, code, field) in [
        (
            add(kind, choice("<p> </p>")),
            "questions.question_invalid",
            "text",
        ),
        (add(kind, worth_nothing), "questions.question_invalid", "mark"),
        (
            add(kind, without_right),
            "questions.definition_invalid",
            "definition.options",
        ),
        (
            add("question_riddle", choice("<p>Words</p>")),
            "questions.type_unknown",
            "type",
        ),
    ] {
        let error = w
            .questions
            .add_question(&w.teacher, w.course.scope, new)
            .await
            .unwrap_err();
        assert_eq!((error.code(), error.fields()[0].field.as_str()), (code, field));
    }
    assert_eq!(w.count("question").await, 0);
    w.drop().await;
}

#[tokio::test]
async fn questions_are_found_by_their_words_their_tags_and_how_they_stand_a_page_at_a_time() {
    let w = world().await;
    let scope = w.course.scope;
    for number in 1..=5 {
        let mut fields = choice(&format!("<p>Órbita número {number}</p>"));
        fields.tags = vec![" Física ".to_owned(), "física".to_owned()];
        fields.ready = number % 2 == 0;
        w.add(scope, fields, None).await;
    }
    w.add(scope, choice("<p>Momentum</p>"), None).await;
    let by = |change: fn(&mut QuestionFilter)| {
        let mut filter = QuestionFilter::default();
        change(&mut filter);
        filter
    };
    assert_eq!(
        w.names(&w.teacher, scope, by(|f| f.search = Some("orbita 3".into())))
            .await,
        ["Órbita número 3"]
    );
    assert_eq!(
        w.names(&w.teacher, scope, by(|f| f.tag = Some("física".into())))
            .await
            .len(),
        5
    );
    assert_eq!(
        w.names(&w.teacher, scope, by(|f| f.state = Some(State::Draft)))
            .await
            .len(),
        3
    );
    assert_eq!(
        w.names(
            &w.teacher,
            scope,
            by(|f| f.kind = Some("question_short_answer".into()))
        )
        .await
        .len(),
        0
    );
    assert_eq!(
        w.questions.bank(&w.teacher, scope).await.unwrap().tags,
        ["física"]
    );

    let mut seen = Vec::new();
    let mut after: Option<String> = None;
    loop {
        let page = PageRequest::new(Some(4), after.as_deref()).unwrap();
        let found = w
            .questions
            .questions(&w.teacher, scope, &QuestionFilter::default(), &page)
            .await
            .unwrap();
        seen.extend(found.items.into_iter().map(|q| q.name));
        after = found.next.map(|next| next.encode());
        if after.is_none() {
            break;
        }
    }
    assert_eq!(seen.len(), 6);
    assert_eq!(seen[0], "Momentum", "the last changed comes first");
    w.drop().await;
}

#[tokio::test]
async fn a_question_is_tried_as_a_learner_sees_it_and_nothing_is_kept() {
    let w = world().await;
    let trial = |answer| Trial {
        kind: "question_multiple_choice".to_owned(),
        definition: choice("").definition,
        seed: 7,
        answer,
    };
    let seen = w
        .questions
        .try_question(&w.teacher, w.course.scope, trial(None))
        .await
        .unwrap();
    assert!(
        seen.graded.is_none() && seen.right.is_none(),
        "nothing is told before it is answered"
    );
    let Asks::Choose { choices, .. } = &seen.parts[0].asks else {
        panic!("it asks to choose");
    };
    let newton = choices
        .iter()
        .find(|c| format!("{:?}", c.says).contains("Newton"))
        .unwrap();
    let answer = Answer::of(
        "answer",
        Given::Chosen {
            keys: vec![newton.key.clone()],
        },
    );
    let told = w
        .questions
        .try_question(&w.teacher, w.course.scope, trial(Some(answer.clone())))
        .await
        .unwrap();
    assert_eq!(told.parts, seen.parts, "the same seed gives the same order");
    assert_eq!(told.graded.unwrap().fraction, Some("1".parse().unwrap()));
    assert_eq!(told.right, Some(answer));
    assert_eq!(w.count("question").await, 0);
    let error = w
        .questions
        .try_question(&w.learner, w.course.scope, trial(None))
        .await
        .unwrap_err();
    assert_eq!(error.code(), "questions.bank_not_found");
    w.drop().await;
}
