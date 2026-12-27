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

//! What the settings of a forum mean.

use std::collections::BTreeMap;

use kampus_activity_forum::service::rules::{Rules, of};
use kampus_activity_forum::{Closed, Kind, Told};
use kampus_common::Timestamp;
use serde_json::{Value, json};

/// The rules of some settings.
fn rules(settings: &Value) -> Rules {
    let settings: BTreeMap<String, Value> = serde_json::from_value(settings.clone()).unwrap();
    of(&settings, 5)
}

/// A moment.
fn at(text: &str) -> Timestamp {
    Timestamp::parse_rfc3339(text).unwrap()
}

#[test]
fn a_forum_without_settings_is_open_to_all_without_limits() {
    let rules = rules(&json!({}));
    assert_eq!(rules.kind, Kind::Discussions);
    assert!(rules.answered() && !rules.led() && !rules.one_each);
    assert_eq!(
        (rules.limit, rules.idle_days, rules.edit_minutes),
        (None, None, 5)
    );
}

#[test]
fn announcements_are_answered_only_when_they_say_so() {
    assert!(!rules(&json!({ "kind": "announcements" })).answered());
    assert!(rules(&json!({ "kind": "announcements", "answered_announcements": true })).answered());
    assert!(rules(&json!({ "kind": "questions" })).answered());
}

#[test]
fn how_much_people_are_told_goes_by_the_kind_unless_the_forum_says() {
    let told = |settings: Value| {
        let rules = rules(&settings);
        (rules.told, rules.always)
    };
    for (kind, usual) in [
        ("discussions", (Told::Mine, false)),
        ("single", (Told::Mine, false)),
        ("questions", (Told::Started, false)),
        ("announcements", (Told::Started, true)),
    ] {
        assert_eq!(
            told(json!({ "kind": kind, "following": "usual" })),
            usual,
            "{kind}"
        );
    }
    let of = |following: &str| told(json!({ "kind": "announcements", "following": following }));
    assert_eq!(of("mine"), (Told::Mine, false));
    assert_eq!(of("everything"), (Told::Everything, false));
    assert_eq!(told(json!({ "following": "always" })), (Told::Started, true));
}

#[test]
fn whoever_leads_starts_announcements_and_questions() {
    let led = |kind: &str| rules(&json!({ "kind": kind })).led();
    assert!(led("announcements") && led("questions"));
    assert!(!led("discussions") && !led("single"));
}

#[test]
fn one_each_is_of_the_forums_everybody_starts_discussions_in() {
    assert!(rules(&json!({ "one_each": true })).one_each);
    assert!(!rules(&json!({ "one_each": true, "kind": "questions" })).one_each);
}

#[test]
fn a_discussion_closes_by_hand_or_when_nobody_writes_in_it() {
    let rules = rules(&json!({ "idle_days": 7 }));
    let (last, soon, late) = (
        at("2026-03-01T10:00:00Z"),
        at("2026-03-08T09:59:59Z"),
        at("2026-03-08T10:00:00Z"),
    );
    assert_eq!(rules.closed((false, None), last, soon), None);
    assert_eq!(rules.closed((false, None), last, late), Some(Closed::Idle));
    assert_eq!(
        rules.closed((true, None), last, late),
        None,
        "the only one stays open"
    );
    assert_eq!(
        rules.closed((false, Some(last)), last, soon),
        Some(Closed::ByHand)
    );
}

#[test]
fn what_was_written_is_changed_for_some_minutes() {
    let rules = rules(&json!({}));
    let written = at("2026-03-01T10:00:00Z");
    assert!(rules.still_editable(written, at("2026-03-01T10:04:59Z")));
    assert!(!rules.still_editable(written, at("2026-03-01T10:05:00Z")));
}

#[test]
fn a_limit_is_a_number_of_messages_in_some_hours() {
    assert_eq!(rules(&json!({ "limit_messages": 3 })).limit, Some((3, 24)));
    assert_eq!(
        rules(&json!({ "limit_messages": 3, "limit_hours": 2 })).limit,
        Some((3, 2))
    );
    assert_eq!(rules(&json!({ "limit_messages": 0 })).limit, None);
}
