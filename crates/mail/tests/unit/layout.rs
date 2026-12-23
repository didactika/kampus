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
// @package   kampus-mail
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The page of a message: what a brand puts in it, and that nothing written into it runs.

use kampus_mail::Action;
use kampus_mail::layout::{Brand, DEFAULT_COLOUR, page, paragraphs};

/// A brand of a campus.
fn brand() -> Brand {
    Brand {
        name: "Campus <Norte>".to_owned(),
        colour: "#12343b".to_owned(),
        logo: None,
        foot: "Sent by Campus Norte & friends".to_owned(),
    }
}

#[test]
fn a_page_carries_the_brand_the_subject_the_text_and_the_button() {
    let action = Action {
        label: "Set your password".to_owned(),
        url: "https://campus.example/invitation#token=abc".to_owned(),
    };
    let html = page(
        &brand(),
        "es",
        "Welcome",
        "Hello.\n\nSee you soon.",
        Some(&action),
    );
    assert!(html.starts_with("<!doctype html><html lang=\"es\">"));
    assert!(
        html.contains("background:#12343b;color:#ffffff;"),
        "the colour of the campus, with text that reads over it"
    );
    assert!(html.contains("Campus &lt;Norte&gt;"), "its name, as text");
    assert!(html.contains(">Welcome</h1>"));
    assert!(
        html.contains(
            "<p style=\"margin:0 0 16px;\">Hello.</p><p style=\"margin:0 0 16px;\">See you soon.</p>"
        )
    );
    assert!(html.contains("href=\"https://campus.example/invitation#token=abc\""));
    assert!(html.contains(">Set your password</a>"));
    assert!(html.contains("Sent by Campus Norte &amp; friends"));
}

#[test]
fn an_address_that_ends_the_text_goes_under_the_button() {
    let url = "https://campus.example/invitation#token=abc".to_owned();
    let action = Action {
        label: "Open".to_owned(),
        url: url.clone(),
    };
    let html = page(&brand(), "en", "Hi", &format!("Hello.\n\n{url}"), Some(&action));
    let button = html.find(">Open</a>").unwrap();
    assert!(html[button..].contains(&format!(">{url}</a>")));
    assert!(!html[..button].contains(&format!(">{url}</a>")));
}

#[test]
fn a_logo_stands_for_the_name_and_a_light_colour_takes_dark_text() {
    let light = Brand {
        colour: "#ffe08a".to_owned(),
        logo: Some("cid:logo".to_owned()),
        ..brand()
    };
    let html = page(&light, "en", "Hi", "Text", None);
    assert!(html.contains("<img src=\"cid:logo\" alt=\"Campus &lt;Norte&gt;\""));
    assert!(html.contains("background:#ffe08a;color:#101820;"));
    assert!(
        !html.contains("border-radius:999px"),
        "no button without somewhere to lead"
    );
}

#[test]
fn what_is_not_a_colour_is_the_default_and_nothing_written_runs() {
    let odd = Brand {
        colour: "red;\"><script>".to_owned(),
        ..brand()
    };
    let html = page(
        &odd,
        "en",
        "<script>alert(1)</script>",
        "<img src=x onerror=1>",
        None,
    );
    assert!(html.contains(&format!("background:{DEFAULT_COLOUR};")));
    assert!(!html.contains("<script>"));
    assert!(!html.contains("<img src=x"));
    assert!(html.contains("&lt;img src=x onerror=1&gt;"));
}

#[test]
fn addresses_in_the_text_become_links_and_lines_are_kept() {
    let html = paragraphs("Open https://campus.example/a?b=1&c=2.\nThen come back.");
    assert_eq!(
        html,
        "<p style=\"margin:0 0 16px;\">Open <a href=\"https://campus.example/a?b=1&amp;c=2\" \
         style=\"color:#0b5cad;word-break:break-all;\">https://campus.example/a?b=1&amp;c=2</a>.<br>Then come back.</p>"
    );
}
