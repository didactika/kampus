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
// @package   kampus-files
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The headers content is served with, by the API or by the store: inline when it cannot run and an
//! attachment otherwise, with the name of the file, kept privately for the life of a link.

use std::fmt::Write;

use crate::support::sniff;

/// How long a browser keeps served content: privately, for the life of a link.
pub const CACHE_CONTROL: &str = "private, max-age=300";

/// The `Content-Disposition` of a file of a name and a media type. A name with letters outside ASCII, which a header
/// cannot hold as they are, goes encoded in `filename*` as well (RFC 6266), and browsers save the file with that one.
#[must_use]
pub fn disposition(name: &str, media_type: &str) -> String {
    let kind = if sniff::active(media_type) {
        "attachment"
    } else {
        "inline"
    };
    named(kind, name)
}

/// The `Content-Disposition` of what is always saved, with its name.
#[must_use]
pub fn attachment(name: &str) -> String {
    named("attachment", name)
}

/// A disposition with a name.
fn named(kind: &str, name: &str) -> String {
    let plain: String = name
        .chars()
        .map(|c| match c {
            '"' | '\\' => '_',
            c if c == ' ' || c.is_ascii_graphic() => c,
            _ => '_',
        })
        .collect();
    if name.is_ascii() {
        format!("{kind}; filename=\"{plain}\"")
    } else {
        format!("{kind}; filename=\"{plain}\"; filename*=UTF-8''{}", encoded(name))
    }
}

/// A name as `filename*` takes it: every byte outside the characters it allows, percent-encoded (RFC 8187).
fn encoded(name: &str) -> String {
    name.bytes().fold(String::new(), |mut out, byte| {
        if byte.is_ascii_alphanumeric() || b"!#$&+-.^_`|~".contains(&byte) {
            out.push(char::from(byte));
        } else {
            let _ = write!(out, "%{byte:02X}");
        }
        out
    })
}
