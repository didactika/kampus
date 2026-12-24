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
// @package   kampus-sample-local-suggestions
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! A box where anyone leaves a suggestion, and a page where whoever may read them does.

use kampus_sdk::prelude::*;
use kampus_sdk::{people, view};
use serde::{Deserialize, Serialize};

/// The longest suggestion, as the table takes it.
const LONGEST: u32 = 2000;

/// The suggestions of a page of the list.
const PAGE: u32 = 20;

/// A row of the table `suggestion`.
#[derive(Serialize, Deserialize)]
struct Suggestion {
    /// The suggestion.
    id: String,
    /// Who left it; nobody once their account is deleted.
    account: Option<String>,
    /// What it says.
    text: String,
    /// When it was left.
    left_at: String,
}

/// What the form sends.
#[derive(Deserialize)]
struct New {
    /// What the suggestion says.
    text: String,
}

/// The pages.
struct Suggestions;

impl Plugin for Suggestions {}

impl Pages for Suggestions {
    fn render(page: &Page) -> Result<View> {
        match page.name.as_str() {
            "index" => form(),
            "all" => list(1),
            _ => Err(Problem::not_found("page.unknown")),
        }
    }

    fn act(page: &Page, action: &Action) -> Result<Answer> {
        match (page.name.as_str(), action.name.as_str()) {
            ("index", "leave") => leave(action),
            ("all", "turn") => Ok(Answer::view(list(action.input()?)?)),
            _ => Err(Problem::not_found("action.unknown")),
        }
    }
}

/// Keeps what somebody wrote.
fn leave(action: &Action) -> Result<Answer> {
        let New { text: said } = action.filled()?;
        let said = said.trim().to_owned();
        if said.is_empty() {
            return Err(Problem::invalid("suggestions.empty").field("text", "required"));
        }
        let left = Suggestion {
            id: new_id(),
            account: Some(signed_in()?),
            text: said,
            left_at: caller().now,
        };
        storage::apply([
            storage::insert("suggestion", &left)?,
            storage::publish("suggestion_left", Some(&left.id), &json!({ "suggestion": left.id }))?,
        ])?;
        Ok(Answer::view(form()?).toast(Tone::Success, text("thanks")))
}

/// The page where a suggestion is left.
fn form() -> Result<View> {
    let mut view = View::new().title(text("page.index"));
    let welcome: String = setting("welcome")?;
    if !welcome.is_empty() {
        view = view.with(Text::new(welcome));
    }
    let lines = Input::Lines {
        value: String::new(),
        max: LONGEST,
    };
    let field = Field::new("text", text("suggestion"), lines).required();
    view = view.with(Form::new(text("leave"), Press::new("leave")).field(field));
    if may("local_suggestions.read") {
        view = view.with(Link::new(text("page.all"), "/local/suggestions/all"));
    }
    Ok(view)
}

/// The page where they are read, the newest first, from one of its pages.
fn list(number: u32) -> Result<View> {
    let number = number.clamp(1, 500);
    let all = storage::rows("suggestion");
    let total = all.count()?;
    let left: Vec<Suggestion> = all
        .descending("left_at")
        .page(PAGE, (number - 1) * PAGE)
        .read()?;
    let accounts: Vec<String> = left.iter().filter_map(|s| s.account.clone()).collect();
    let names = people::names(&accounts)?;
    let items = left.into_iter().map(|suggestion| {
        let who = names
            .iter()
            .find(|person| Some(&person.account) == suggestion.account.as_ref())
            .map_or_else(|| text("somebody"), |person| person.name.clone());
        Item::new(suggestion.text)
            .about(who)
            .end(Moment::ago(suggestion.left_at))
    });
    let turn = |to: u32| Press::new("turn").input(to);
    let pages = view::Pages {
        text: None,
        previous: (number > 1).then(|| turn(number - 1)),
        next: (u64::from(number * PAGE) < total).then(|| turn(number + 1)),
    };
    Ok(View::new()
        .title(text("page.all"))
        .with(List::new(items).empty(text("none")).pages(pages)))
}

kampus_sdk::pages!(Suggestions);
