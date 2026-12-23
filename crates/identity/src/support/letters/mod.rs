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
// @package   kampus-identity
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The letters of identity: what each notice says to the owner of an account, in their language, with the
//! link it leads to. The texts live in a file per language beside this one; adding a language is adding its
//! file here. A language without a file reads the English one.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use crate::ports::courier::Notice;

/// The language read when the one asked for has no file.
const FALLBACK: &str = "en";

/// The texts of each language, as their files hold them.
const FILES: &[(&str, &str)] = &[("en", include_str!("en.json")), ("es", include_str!("es.json"))];

/// A notice written for its reader.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Letter {
    /// Its subject.
    pub subject: String,
    /// Its text, in paragraphs separated by a blank line.
    pub text: String,
    /// The button it leads with: what it says and where it leads.
    pub action: Option<(String, String)>,
}

/// The texts of every language, read once.
fn texts() -> &'static BTreeMap<&'static str, BTreeMap<String, String>> {
    static TEXTS: OnceLock<BTreeMap<&'static str, BTreeMap<String, String>>> = OnceLock::new();
    TEXTS.get_or_init(|| {
        FILES
            .iter()
            .map(|(language, file)| (*language, serde_json::from_str(file).unwrap_or_default()))
            .collect()
    })
}

/// A text of a language, or the English one.
fn text(language: &str, key: &str) -> String {
    let base = language.split(['-', '_']).next().unwrap_or(FALLBACK);
    let all = texts();
    all.get(language)
        .and_then(|t| t.get(key))
        .or_else(|| all.get(base).and_then(|t| t.get(key)))
        .or_else(|| all.get(FALLBACK).and_then(|t| t.get(key)))
        .cloned()
        .unwrap_or_default()
}

/// The languages letters are written in.
#[must_use]
pub fn languages() -> Vec<&'static str> {
    FILES.iter().map(|(language, _)| *language).collect()
}

/// The letter of a notice in a language, with its links under the address of the web client.
#[must_use]
pub fn letter(notice: &Notice, language: &str, client: &str) -> Letter {
    let name = notice.name();
    let client = client.trim_end_matches('/');
    let link = match notice {
        Notice::Invitation { token } => Some(format!("{client}/invitation#token={token}")),
        Notice::ConfirmEmail { token } => Some(format!("{client}/sign-up/confirm#token={token}")),
        Notice::Recovery { token } => Some(format!("{client}/recovery/complete#token={token}")),
        Notice::ConfirmNewEmail { token } => Some(format!("{client}/email/confirm#token={token}")),
        Notice::AlreadyRegistered => Some(format!("{client}/sign-in")),
        _ => None,
    };
    let mut body = text(language, &format!("{name}.text"));
    if let Notice::EmailCode { code } = notice {
        body = body.replace("{code}", code);
    }
    let label = text(language, &format!("{name}.action"));
    Letter {
        subject: text(language, &format!("{name}.subject")),
        text: match &link {
            Some(link) => format!("{body}\n\n{link}"),
            None => body,
        },
        action: link.filter(|_| !label.is_empty()).map(|link| (label, link)),
    }
}
