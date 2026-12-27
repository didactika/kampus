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
// @package   kampus-question
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
//! A type of question as its plugin writes it, over its own Rust type instead of JSON.

use kampus_common::{Error, FieldError, Result};
use kampus_module::schema_of;
use schemars::JsonSchema;
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::{Answer, Graded, Part, QuestionText, QuestionTypeDeclaration, Shown};

/// A text with format of a definition, to be read or changed where it is.
#[derive(Debug)]
pub struct PlacedText<'d> {
    /// Which of its texts it is, the same each time: `option:<id>`. At most 100 characters.
    pub place: String,
    /// When it may be read.
    pub shown: Shown,
    /// The text.
    pub html: &'d mut String,
}

/// A type of question over the type of its definition.
pub trait QuestionKind {
    /// What a question of this type keeps, besides its name, its text and what every question has.
    type Definition: Serialize + DeserializeOwned + JsonSchema;

    /// Checks a definition and leaves it as it is kept.
    ///
    /// # Errors
    ///
    /// `validation`, with the fields that are wrong.
    fn check(definition: &mut Self::Definition) -> Result<()>;

    /// The texts with format of a definition, always in the same order.
    fn texts(definition: &mut Self::Definition) -> Vec<PlacedText<'_>>;

    /// The parts of a question, with their choices as they were written.
    fn parts(definition: &Self::Definition) -> Vec<Part>;

    /// The right answer, or one of them; none when there is none to tell.
    fn right(definition: &Self::Definition) -> Option<Answer>;

    /// Grades an answer, by the keys of [`QuestionKind::parts`]. It was found to fit them.
    fn grade(definition: &Self::Definition, answer: &Answer) -> Graded;
}

/// The definition a JSON value holds.
fn read<K: QuestionKind>(value: Value) -> Result<K::Definition> {
    serde_json::from_value(value).map_err(|error| {
        Error::validation(
            "questions.definition_invalid",
            vec![FieldError::new("definition".to_owned(), "shape")],
        )
        .with_source(error)
    })
}

/// A definition as JSON.
fn written<K: QuestionKind>(definition: &K::Definition) -> Result<Value> {
    serde_json::to_value(definition)
        .map_err(|error| Error::internal("questions.definition_unwritten").with_source(error))
}

/// Checks a definition.
fn check<K: QuestionKind>(value: Value) -> Result<Value> {
    let mut definition = read::<K>(value)?;
    K::check(&mut definition)?;
    written::<K>(&definition)
}

/// The texts of a definition.
fn texts<K: QuestionKind>(value: &Value) -> Result<Vec<QuestionText>> {
    let mut definition = read::<K>(value.clone())?;
    let texts = K::texts(&mut definition).into_iter().map(|text| QuestionText {
        place: text.place,
        shown: text.shown,
        html: std::mem::take(text.html),
    });
    Ok(texts.collect())
}

/// A definition with other texts.
fn with_texts<K: QuestionKind>(value: Value, texts: Vec<String>) -> Result<Value> {
    let mut definition = read::<K>(value)?;
    for (text, html) in K::texts(&mut definition).into_iter().zip(texts) {
        *text.html = html;
    }
    written::<K>(&definition)
}

/// The parts of a question.
fn parts<K: QuestionKind>(value: &Value) -> Result<Vec<Part>> {
    read::<K>(value.clone()).map(|definition| K::parts(&definition))
}

/// The right answer of a question.
fn right<K: QuestionKind>(value: &Value) -> Result<Option<Answer>> {
    read::<K>(value.clone()).map(|definition| K::right(&definition))
}

/// Grades an answer.
fn grade<K: QuestionKind>(value: &Value, answer: &Answer) -> Result<Graded> {
    read::<K>(value.clone()).map(|definition| K::grade(&definition, answer))
}

/// The declaration of a type of question: its code, what it asks in one sentence, and its icon.
#[must_use]
pub const fn declare<K: QuestionKind>(
    code: &'static str,
    summary: &'static str,
    icon: &'static str,
    asks: bool,
) -> QuestionTypeDeclaration {
    QuestionTypeDeclaration {
        code,
        summary,
        icon,
        asks,
        definition: schema_of::<K::Definition>,
        check: check::<K>,
        texts: texts::<K>,
        with_texts: with_texts::<K>,
        parts: parts::<K>,
        right: right::<K>,
        grade: grade::<K>,
    }
}
