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
// @package   kampus-activity-forum
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! What the settings of a forum mean, without anything kept: who starts and who answers, until when, and for how long
//! somebody may change what they wrote.

use std::collections::BTreeMap;

use kampus_common::Timestamp;
use serde_json::Value;

use crate::settings::activities::{
    ANSWERED_ANNOUNCEMENTS, FOLLOWING, IDLE_DAYS, KIND, LIMIT_HOURS, LIMIT_MESSAGES, MAX_FILE_MB, MAX_FILES,
    ONE_EACH,
};
use crate::{Closed, Kind, Told};

/// What a forum asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rules {
    /// Who starts discussions and who reads what.
    pub kind: Kind,
    /// Whether each person starts one at most.
    pub one_each: bool,
    /// Whether announcements are answered.
    pub answered_announcements: bool,
    /// For how many minutes somebody may change what they wrote.
    pub edit_minutes: i64,
    /// How many files a message takes.
    pub max_files: i64,
    /// The size of the largest, in megabytes.
    pub max_file_mb: i64,
    /// After how many days without messages a discussion closes by itself.
    pub idle_days: Option<i64>,
    /// How much of it whoever chose nothing is told of.
    pub told: Told,
    /// Whether everybody is told of what starts, whatever they chose.
    pub always: bool,
    /// How many messages each person writes at most, and in how many hours.
    pub limit: Option<(i64, i64)>,
}

/// How much people are told of without choosing, and whether they choose less, for a setting and a kind: by default what
/// is announced reaches everybody, what is asked reaches whoever does not say otherwise, and the rest whoever wants it.
fn following(setting: &str, kind: Kind) -> (Told, bool) {
    match (setting, kind) {
        ("always", _) | ("usual", Kind::Announcements) => (Told::Started, true),
        ("started", _) | ("usual", Kind::Questions) => (Told::Started, false),
        ("everything", _) => (Told::Everything, false),
        _ => (Told::Mine, false),
    }
}

/// The rules the settings of a forum say, where somebody may change what they wrote for some minutes.
#[must_use]
pub fn of(settings: &BTreeMap<String, Value>, edit_minutes: i64) -> Rules {
    let number = |key: &str, without: i64| settings.get(key).and_then(Value::as_i64).unwrap_or(without);
    let on = |key: &str| settings.get(key).and_then(Value::as_bool).unwrap_or(false);
    let kind = Kind::read(settings.get(KIND).and_then(Value::as_str).unwrap_or_default());
    let most = number(LIMIT_MESSAGES, 0);
    let wanted = settings.get(FOLLOWING).and_then(Value::as_str).unwrap_or("usual");
    let (told, always) = following(wanted, kind);
    Rules {
        kind,
        one_each: on(ONE_EACH) && kind == Kind::Discussions,
        answered_announcements: on(ANSWERED_ANNOUNCEMENTS),
        edit_minutes,
        max_files: number(MAX_FILES, 5),
        max_file_mb: number(MAX_FILE_MB, 50),
        idle_days: Some(number(IDLE_DAYS, 0)).filter(|days| *days > 0),
        told,
        always,
        limit: (most > 0).then(|| (most, number(LIMIT_HOURS, 24).max(1))),
    }
}

impl Rules {
    /// Whether discussions are answered at all.
    #[must_use]
    pub const fn answered(&self) -> bool {
        !matches!(self.kind, Kind::Announcements) || self.answered_announcements
    }

    /// Whether only whoever leads starts discussions.
    #[must_use]
    pub const fn led(&self) -> bool {
        matches!(self.kind, Kind::Announcements | Kind::Questions)
    }

    /// Whether, and why, a discussion is closed at a moment. The one of a forum that is one stays open while the forum
    /// is.
    #[must_use]
    pub fn closed(
        &self,
        (main, closed_at): (bool, Option<Timestamp>),
        last_at: Timestamp,
        now: Timestamp,
    ) -> Option<Closed> {
        if closed_at.is_some() {
            return Some(Closed::ByHand);
        }
        let idle = self.idle_days.filter(|_| !main)?;
        let quiet = now.as_offset_date_time() - last_at.as_offset_date_time();
        (quiet >= time::Duration::days(idle)).then_some(Closed::Idle)
    }

    /// Whether somebody may still change what they wrote at a moment.
    #[must_use]
    pub fn still_editable(&self, written_at: Timestamp, now: Timestamp) -> bool {
        now.as_offset_date_time() - written_at.as_offset_date_time()
            < time::Duration::minutes(self.edit_minutes)
    }
}
