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
// @package   kampus-activity-link
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! Which addresses a link may lead to, and which sites are seen inside the page.

use kampus_activity_link::{safe, shows};

/// An address as it is opened.
fn opened(text: &str) -> Option<String> {
    safe(text).map(String::from)
}

#[test]
fn an_address_is_of_the_web_of_mail_or_a_telephone() {
    assert_eq!(
        opened("https://example.org/a?b=c#d").as_deref(),
        Some("https://example.org/a?b=c#d")
    );
    assert_eq!(
        opened("mailto:office@example.org").as_deref(),
        Some("mailto:office@example.org")
    );
    assert_eq!(opened("tel:+34900100200").as_deref(), Some("tel:+34900100200"));
    for refused in [
        "javascript:alert(1)",
        "data:text/html,x",
        "file:///etc/passwd",
        "vbscript:x",
        "blob:https://example.org/1",
        " JavaScript:alert(1)",
        "java\tscript:alert(1)",
        "/admin",
        "//example.org",
        "chapter one",
        "",
    ] {
        assert_eq!(opened(refused), None, "{refused:?}");
    }
}

#[test]
fn an_address_written_without_its_scheme_is_of_a_secure_site() {
    assert_eq!(
        opened(" example.org/library ").as_deref(),
        Some("https://example.org/library")
    );
    assert_eq!(
        opened("example.org:8443/x").as_deref(),
        Some("https://example.org:8443/x")
    );
}

#[test]
fn an_address_does_not_carry_a_name_nor_a_password() {
    assert_eq!(opened("https://example.org@evil.example.com/"), None);
    assert_eq!(opened("https://ana:secret@example.org/"), None);
}

#[test]
fn a_site_is_seen_inside_when_its_campus_names_it() {
    let allowed = "video.example.org\n\n  *.Example.com \n";
    let seen = |address: &str| shows(allowed, &[], &safe(address).unwrap());
    assert!(seen("https://video.example.org/embed/1"));
    assert!(seen("https://maps.example.com/"));
    assert!(seen("https://a.b.example.com/"));
    for refused in [
        "https://example.com/",
        "https://notexample.com/",
        "http://video.example.org/",
        "https://video.example.org.evil.test/",
        "https://example.org/",
        "mailto:a@video.example.org",
    ] {
        assert!(!seen(refused), "{refused}");
    }
}

#[test]
fn the_campus_is_never_seen_inside_itself() {
    let own = ["campus.example.org", "api.example.org"].map(str::to_owned);
    let allowed = "*.example.org\ncampus.example.org\napi.example.org";
    let seen = |address: &str| shows(allowed, &own, &safe(address).unwrap());
    assert!(seen("https://video.example.org/"));
    for refused in [
        "https://campus.example.org/courses",
        "https://CAMPUS.example.org/",
        "https://campus.example.org./",
        "https://campus.example.org:8443/",
        "https://api.example.org/api/v1/files",
    ] {
        assert!(!seen(refused), "{refused}");
    }
}
