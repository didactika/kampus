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
// @package   kampus-activity-choice
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! What the settings of a choice say, read once for whoever needs them.

use std::collections::{BTreeMap, BTreeSet};

use kampus_activities::{Module, Window};
use kampus_common::{Error, FieldError, Result};
use serde_json::Value;
use uuid::Uuid;

use crate::Shown;
use crate::settings::activities::{CHANGE, NAMED, OPTIONS, RESULTS, SEVERAL, SHOW_LEFT};

/// An option as its teacher wrote it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Written {
    /// The option.
    pub(super) id: Uuid,
    /// What it says.
    pub(super) text: String,
    /// How many people may choose it; none without a limit.
    pub(super) places: Option<i64>,
}

/// The options of some settings, in their order.
pub(super) fn options(settings: &BTreeMap<String, Value>) -> Vec<Written> {
    let rows = settings.get(OPTIONS).and_then(Value::as_array);
    rows.into_iter()
        .flatten()
        .filter_map(|row| {
            Some(Written {
                id: row["id"].as_str()?.parse().ok()?,
                text: row["text"].as_str().unwrap_or_default().to_owned(),
                places: row["places"].as_i64().filter(|places| *places > 0),
            })
        })
        .collect()
}

/// When learners see the results.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum When {
    /// Never.
    Never,
    /// Once they have chosen.
    AfterAnswering,
    /// Once it closes.
    AfterClosing,
    /// Always.
    Always,
}

/// What a choice allows.
#[allow(clippy::struct_excessive_bools, reason = "each is a setting of its own")]
#[derive(Debug, Clone)]
pub(super) struct Rules {
    /// Its options.
    pub(super) options: Vec<Written>,
    /// Whether several may be chosen.
    pub(super) several: bool,
    /// Whether an answer may change.
    pub(super) change: bool,
    /// Whether how many places are left is told.
    pub(super) show_left: bool,
    /// Whether learners see who chose what.
    pub(super) named: bool,
    /// When learners see the results.
    when: When,
}

impl Rules {
    /// Those of a course module.
    pub(super) fn of(module: &Module) -> Self {
        Self::written(&module.settings)
    }

    /// Those of some settings.
    pub(super) fn written(settings: &BTreeMap<String, Value>) -> Self {
        let on = |key: &str, default| {
            let value = settings.get(key).and_then(Value::as_bool);
            value.unwrap_or(default)
        };
        Self {
            options: options(settings),
            several: on(SEVERAL, false),
            change: on(CHANGE, true),
            show_left: on(SHOW_LEFT, true),
            named: on(NAMED, false),
            when: match settings.get(RESULTS).and_then(Value::as_str) {
                Some("never") => When::Never,
                Some("after_closing") => When::AfterClosing,
                Some("always") => When::Always,
                _ => When::AfterAnswering,
            },
        }
    }

    /// What somebody asks for, each option once: they are of the choice, and only one unless several may be chosen.
    pub(super) fn checked(&self, asked: &[Uuid]) -> Result<Vec<Uuid>> {
        let refused = |code, rule: &str| Err(Error::validation(code, vec![FieldError::new("options", rule)]));
        let asked: BTreeSet<Uuid> = asked.iter().copied().collect();
        if !asked.iter().all(|id| self.options.iter().any(|o| o.id == *id)) {
            return refused("activity_choice.option_unknown", "one_of");
        }
        if asked.len() > 1 && !self.several {
            return refused("activity_choice.only_one", "max");
        }
        Ok(asked.into_iter().collect())
    }

    /// Whether learners ever see who chose what.
    pub(super) fn tells_names(&self) -> bool {
        self.named && self.when != When::Never
    }

    /// Whether a learner sees the results, given whether they have chosen, the moment and how many people did.
    pub(super) fn shown(&self, answered: bool, window: Window, people: i64) -> Shown {
        match self.when {
            When::Never => Shown::Never,
            When::AfterAnswering if !answered => Shown::AfterAnswering,
            When::AfterClosing if window != Window::Closed => Shown::AfterClosing,
            _ if !self.named && people < super::FEWEST => Shown::TooFew,
            _ => Shown::Shown,
        }
    }
}
