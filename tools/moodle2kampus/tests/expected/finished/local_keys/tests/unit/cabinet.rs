// This file is part of local_keys, a plugin of Kampus.
//
// Converted from local_keys 1.0.0 (2026060100) with moodle2kampus on 2026-12-24, which changed it.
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

//! The cabinet of keys, without its database.

use kampus_local_keys::Keys;

#[test]
fn the_code_after_another_one_counts_one_more() {
    assert_eq!(Keys::next_code(""), "K-001");
    assert_eq!(Keys::next_code("K-008"), "K-009");
    assert_eq!(Keys::next_code("LAB-999"), "LAB-1000");
    assert_eq!(Keys::next_code("K"), "K-001");
    assert_eq!(Keys::next_code("K-7-old"), "K-008");
}

/// The line of some rooms.
fn line(rooms: &[&str]) -> String {
    let rooms: Vec<String> = rooms.iter().map(|&room| room.to_owned()).collect();
    Keys::rooms_line(&rooms)
}

#[test]
fn the_rooms_go_once_and_in_the_order_people_expect() {
    assert_eq!(line(&[" taller", "Aula 1", "", "taller"]), "Aula 1, taller");
    assert_eq!(line(&["Lab 10", "lab 9", "Atrium"]), "Atrium, lab 9, Lab 10");
    assert_eq!(line(&[]), "");
}
