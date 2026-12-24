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
// @package   kampus-calendar
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! iCalendar: what a feed writes and what a subscription reads.

use jiff::Timestamp;
use kampus_calendar::support::ical::{Event, is_calendar, read, write};

/// A moment from its text.
fn at(text: &str) -> Timestamp {
    text.parse().unwrap()
}

/// An event of an hour.
fn event(uid: &str, title: &str) -> Event {
    Event {
        uid: uid.to_owned(),
        sequence: 0,
        title: title.to_owned(),
        description: Some("Room 2, bring a pen".to_owned()),
        starts_at: at("2030-01-07T09:00:00Z"),
        ends_at: at("2030-01-07T10:00:00Z"),
        all_day: false,
        time_zone: None,
        recurrence: Some("FREQ=WEEKLY;COUNT=3".to_owned()),
    }
}

#[test]
fn what_a_feed_writes_reads_back_the_same() {
    let long =
        "A very long title that goes on and on, with commas; semicolons and accents como acción".repeat(2);
    let events = [event("1@kampus", &long), event("2@kampus", "Exam")];
    let text = write("My calendar", &events, at("2030-01-01T00:00:00Z"));
    assert!(text.starts_with("BEGIN:VCALENDAR\r\n"));
    assert!(text.lines().all(|l| l.len() <= 76), "lines are folded");
    assert!(
        text.replace("\r\n ", "")
            .contains(r"SUMMARY:A very long title that goes on and on\, with commas\; "),
        "text is escaped"
    );
    assert_eq!(read(&text), events);
}

#[test]
fn a_subscription_reads_utc_local_and_whole_day_events_and_leaves_out_the_rest() {
    let text = "BEGIN:VCALENDAR\r\nBEGIN:VEVENT\r\nUID:a\r\nSEQUENCE:2\r\nSUMMARY:Local\r\n\
DTSTART;TZID=Europe/Madrid:20300701T090000\r\nDTEND;TZID=Europe/Madrid:20300701T100000\r\nEND:VEVENT\r\n\
BEGIN:VEVENT\r\nUID:b\r\nSUMMARY:Holiday\r\nDTSTART;VALUE=DATE:20300815\r\nEND:VEVENT\r\n\
BEGIN:VEVENT\r\nUID:c\r\nSUMMARY:Gone\r\nSTATUS:CANCELLED\r\nDTSTART:20300101T090000Z\r\nEND:VEVENT\r\n\
BEGIN:VEVENT\r\nSUMMARY:No uid\r\nDTSTART:20300101T090000Z\r\nEND:VEVENT\r\n\
BEGIN:VEVENT\r\nUID:d\r\nSUMMARY:Bad rule\r\nDTSTART:20300101T090000Z\r\nRRULE:FREQ=SECONDLY\r\nEND:VEVENT\r\n\
END:VCALENDAR\r\n";
    let events = read(text);
    assert_eq!(events.len(), 3);
    assert_eq!(
        events[0].starts_at,
        at("2030-07-01T07:00:00Z"),
        "nine in Madrid in summer"
    );
    assert_eq!(events[0].sequence, 2);
    assert!(events[1].all_day);
    assert_eq!(
        events[1].ends_at,
        at("2030-08-16T00:00:00Z"),
        "a whole day without an end"
    );
    assert_eq!(
        events[2].ends_at,
        at("2030-01-01T10:00:00Z"),
        "an hour without an end"
    );
    assert_eq!(events[2].recurrence, None, "a rule it cannot follow is dropped");
}

#[test]
fn an_alarm_or_a_changed_occurrence_does_not_replace_the_event_it_belongs_to() {
    let text = "BEGIN:VCALENDAR\r\nBEGIN:VEVENT\r\nUID:a\r\nSUMMARY:Class\r\nDESCRIPTION:Room 2\r\n\
DTSTART:20300107T090000Z\r\nDTEND:20300107T100000Z\r\nRRULE:FREQ=WEEKLY\r\n\
BEGIN:VALARM\r\nACTION:DISPLAY\r\nDESCRIPTION:Reminder\r\nTRIGGER:-PT10M\r\nEND:VALARM\r\nEND:VEVENT\r\n\
BEGIN:VEVENT\r\nUID:a\r\nRECURRENCE-ID:20300114T090000Z\r\nSUMMARY:Class (moved)\r\n\
DTSTART:20300115T090000Z\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n";
    let events = read(text);
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].title, "Class");
    assert_eq!(events[0].description.as_deref(), Some("Room 2"));
    assert_eq!(events[0].recurrence.as_deref(), Some("FREQ=WEEKLY"));
}

#[test]
fn a_whole_day_is_written_as_the_day_of_its_time_zone() {
    let day = Event {
        starts_at: at("2030-06-30T22:00:00Z"),
        ends_at: at("2030-07-01T22:00:00Z"),
        all_day: true,
        time_zone: Some("Europe/Madrid".to_owned()),
        recurrence: None,
        ..event("1@kampus", "Holiday")
    };
    let text = write("My calendar", &[day], at("2030-01-01T00:00:00Z"));
    assert!(text.contains("DTSTART;VALUE=DATE:20300701"), "{text}");
    assert!(text.contains("DTEND;VALUE=DATE:20300702"));
}

#[test]
fn only_a_whole_calendar_is_one() {
    for whole in [
        "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nEND:VCALENDAR\r\n",
        "\u{feff}begin:vcalendar\nend:vcalendar",
    ] {
        assert!(is_calendar(whole), "{whole}");
    }
    for other in [
        "",
        "<html><body>Back in five minutes</body></html>",
        "BEGIN:VCALENDAR\r\nBEGIN:VEVENT\r\nUID:a\r\n",
        "END:VCALENDAR",
    ] {
        assert!(!is_calendar(other), "{other}");
    }
}
