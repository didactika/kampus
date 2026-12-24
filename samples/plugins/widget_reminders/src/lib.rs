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
// @package   kampus-sample-widget-reminders
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The reminders each person writes for themselves, on the pages arranged as a grid.

use kampus_sdk::prelude::*;
use serde::{Deserialize, Serialize};

/// The longest reminder, as the table takes it.
const LONGEST: u32 = 200;

/// A row of the table `reminder`.
#[derive(Serialize, Deserialize)]
struct Reminder {
    /// The reminder.
    id: String,
    /// Whose it is.
    account: String,
    /// What it says.
    text: String,
    /// When it was written.
    created_at: String,
}

/// What the form sends.
#[derive(Deserialize)]
struct New {
    /// What the reminder says.
    text: String,
}

/// What the button of a reminder sends.
#[derive(Deserialize)]
struct Chosen {
    /// The reminder.
    id: String,
}

/// The widget.
struct Reminders;

impl Plugin for Reminders {}

impl Widget for Reminders {
    fn render(place: &Place) -> Result<View> {
        let me = signed_in()?;
        let mine: Vec<Reminder> = storage::rows("reminder")
            .eq("account", me)
            .descending("created_at")
            .page(place.setting("shown")?, 0)
            .read()?;
        let items = mine.into_iter().map(|reminder| {
            let done = Button::new(text("done"), "done").input(json!({ "id": reminder.id }));
            Item::new(reminder.text).end(done)
        });
        let field = Field::line("text", text("new"), "", LONGEST).required();
        Ok(View::new()
            .title(text("name"))
            .with(List::new(items).empty(text("none")))
            .with(Form::new(text("add"), Press::new("add")).field(field)))
    }

    fn act(place: &Place, action: &Action) -> Result<Answer> {
        let me = signed_in()?;
        match action.name.as_str() {
            "add" => {
                let New { text } = action.filled()?;
                let text = text.trim().to_owned();
                if text.is_empty() {
                    return Err(Problem::invalid("reminders.empty").field("text", "required"));
                }
                let reminder = Reminder {
                    id: new_id(),
                    account: me,
                    text,
                    created_at: caller().now,
                };
                storage::apply([storage::insert("reminder", &reminder)?])?;
            }
            "done" => {
                let Chosen { id } = action.input()?;
                storage::apply([storage::rows("reminder").eq("id", id).eq("account", me).delete()])?;
            }
            _ => return Err(Problem::not_found("action.unknown")),
        }
        Ok(Answer::view(Self::render(place)?))
    }
}

kampus_sdk::widget!(Reminders);
