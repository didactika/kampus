// This file is part of local_traps, a plugin of Kampus.
//
// Converted from local_traps 1.0.0 (2026060100) with moodle2kampus on 2026-12-24, which changed it.
//
// Copyright 2026 Example Workshop <workshop@example.org>
//
// This program is free software: you can redistribute it and/or modify it under the terms of the
// GNU General Public License as published by the Free Software Foundation, version 3 of
// the License, or (at your option) any later version. It comes WITHOUT ANY WARRANTY; without even the implied
// warranty of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the licence for more details:
// <https://www.gnu.org/licenses/>.
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! What was in `texts`.

use kampus_common::Result;
use serde_json::Value;

use crate::support::{count, filled, trimmed, waiting};

use crate::Traps;

impl Traps {
    /// Whether a text counts as true, which that of a zero does not.
    ///
    /// A draft of `local_traps\texts::counts` (line 28 of `classes/texts.php`): read one against the other before it
    /// is used.
    #[must_use]
    pub fn counts(label: &str) -> bool {
        filled(label)
    }

    /// The text of a zero is taken for none.
    ///
    /// A draft of `local_traps\texts::or_none` (line 38 of `classes/texts.php`): read one against the other before it
    /// is used.
    #[must_use]
    pub fn or_none(label: &str) -> String {
        if !filled(label) {
            return "none".to_owned();
        }
        label.to_owned()
    }

    /// A text against another one that is no number.
    ///
    /// A draft of `local_traps\texts::is_open` (line 51 of `classes/texts.php`): read one against the other before it
    /// is used.
    #[must_use]
    pub fn is_open(label: &str) -> bool {
        label == "open"
    }

    /// A text against that of a number, with its type.
    ///
    /// A draft of `local_traps\texts::is_ten` (line 61 of `classes/texts.php`): read one against the other before it
    /// is used.
    #[must_use]
    pub fn is_ten(label: &str) -> bool {
        label == "10"
    }

    /// A text against that of a number: 10.0 is the same.
    ///
    /// What is left, as the plugin did it:
    ///
    /// - Answers whether a condition holds.
    ///
    /// It stops here because it compares texts that may be numbers without looking at their types (line 72 of
    /// `classes/texts.php`).
    ///
    /// # Errors
    ///
    /// `unavailable` (`local_traps.not_written`) until somebody writes it.
    pub async fn is_ten_loosely(&self, label: &str) -> Result<bool> {
        let _ = label;
        waiting("local_traps\\texts::is_ten_loosely").await
    }

    /// Two texts that may be numbers.
    ///
    /// What is left, as the plugin did it:
    ///
    /// - Answers whether a condition holds.
    ///
    /// It stops here because it compares texts that may be numbers without looking at their types (line 83 of
    /// `classes/texts.php`).
    ///
    /// # Errors
    ///
    /// `unavailable` (`local_traps.not_written`) until somebody writes it.
    pub async fn is_same(&self, label: &str, other: &str) -> Result<bool> {
        let _ = (label, other);
        waiting("local_traps\\texts::is_same").await
    }

    /// A text against an empty one, which that of a zero is not.
    ///
    /// A draft of `local_traps\texts::is_empty_text` (line 92 of `classes/texts.php`): read one against the other
    /// before it is used.
    #[must_use]
    pub fn is_empty_text(label: &str) -> bool {
        label.is_empty()
    }

    /// The number a text starts with.
    ///
    /// What is left, as the plugin did it:
    ///
    /// - Answers what that gives.
    ///
    /// It stops here because it makes `int` of a text (line 103 of `classes/texts.php`).
    ///
    /// # Errors
    ///
    /// `unavailable` (`local_traps.not_written`) until somebody writes it.
    pub async fn number_of(&self, label: &str) -> Result<Value> {
        let _ = label;
        waiting("local_traps\\texts::number_of").await
    }

    /// A half, which may have decimals.
    ///
    /// What is left, as the plugin did it:
    ///
    /// - Answers a number it works out.
    ///
    /// It stops here because it divides, which gives a number with decimals (line 113 of `classes/texts.php`).
    ///
    /// # Errors
    ///
    /// `unavailable` (`local_traps.not_written`) until somebody writes it.
    pub async fn half(&self, weight: i64) -> Result<Value> {
        let _ = weight;
        waiting("local_traps\\texts::half").await
    }

    /// A half without its decimals.
    ///
    /// What is left, as the plugin did it:
    ///
    /// - Answers what that gives.
    ///
    /// It stops here because it uses `intdiv` of the language (line 123 of `classes/texts.php`).
    ///
    /// # Errors
    ///
    /// `unavailable` (`local_traps.not_written`) until somebody writes it.
    pub async fn half_down(&self, weight: i64) -> Result<Value> {
        let _ = weight;
        waiting("local_traps\\texts::half_down").await
    }

    /// What is left of a division, with the sign of the number.
    ///
    /// A draft of `local_traps\texts::rest` (line 132 of `classes/texts.php`): read one against the other before it
    /// is used.
    #[must_use]
    pub fn rest(weight: i64) -> i64 {
        weight % 3
    }

    /// A text without the blanks around it.
    ///
    /// A draft of `local_traps\texts::clean` (line 142 of `classes/texts.php`): read one against the other before it
    /// is used.
    #[must_use]
    pub fn clean(label: &str) -> String {
        trimmed(label).to_owned()
    }

    /// A text in small letters, only those without accents.
    ///
    /// A draft of `local_traps\texts::small` (line 152 of `classes/texts.php`): read one against the other before it
    /// is used.
    #[must_use]
    pub fn small(label: &str) -> String {
        label.to_ascii_lowercase()
    }

    /// In how many pieces a text is cut.
    ///
    /// A draft of `local_traps\texts::parts` (line 162 of `classes/texts.php`): read one against the other before it
    /// is used.
    #[must_use]
    pub fn parts(label: &str) -> i64 {
        count(&label.split(',').map(ToOwned::to_owned).collect::<Vec<String>>())
    }

    /// Falls from one case to the next.
    ///
    /// What is left, as the plugin did it:
    ///
    /// - Answers `size`.
    ///
    /// It stops here because a case of a `switch` goes on with the next one (line 174 of `classes/texts.php`).
    ///
    /// # Errors
    ///
    /// `unavailable` (`local_traps.not_written`) until somebody writes it.
    pub async fn size(&self, weight: i64) -> Result<Value> {
        let _ = weight;
        waiting("local_traps\\texts::size").await
    }

    /// Each case with its end.
    ///
    /// A draft of `local_traps\texts::size_name` (line 192 of `classes/texts.php`): read one against the other before
    /// it is used.
    #[must_use]
    pub fn size_name(weight: i64) -> String {
        if weight == 1 || weight == 2 {
            "small".to_owned()
        } else if weight == 3 {
            "medium".to_owned()
        } else {
            "large".to_owned()
        }
    }

    /// A label, ready for a page.
    ///
    /// A draft of `local_traps\texts::shown` (line 210 of `classes/texts.php`): read one against the other before it
    /// is used.
    #[must_use]
    pub fn shown(label: &str) -> String {
        label.to_owned()
    }

    /// A label with marks around it.
    ///
    /// What is left, as the plugin did it:
    ///
    /// - Answers a text it puts together.
    ///
    /// It stops here because it does something else than show a text that is ready for a page (line 219 of
    /// `classes/texts.php`).
    ///
    /// # Errors
    ///
    /// `unavailable` (`local_traps.not_written`) until somebody writes it.
    pub async fn marked(&self, label: &str) -> Result<String> {
        let _ = label;
        waiting("local_traps\\texts::marked").await
    }

    /// A part of a statement.
    ///
    /// What is left, as the plugin did it:
    ///
    /// - Answers a text it puts together.
    ///
    /// It stops here because it puts together a statement of the database (line 226 of `classes/texts.php`).
    ///
    /// # Errors
    ///
    /// `unavailable` (`local_traps.not_written`) until somebody writes it.
    pub async fn in_order(&self, alias: &str) -> Result<String> {
        let _ = alias;
        waiting("local_traps\\texts::in_order").await
    }
}
