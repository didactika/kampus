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
// @package   kampus-common
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// -----------------------------------------------------------------------------//! The format of what teachers write: rich text with headings, tables, pictures, video, sound and files inside. A file
//! is named by its identifier, `kampus-file:<id>`, never by an address: whoever shows the text gives each reader a link
//! of a few minutes to the files they may read. Nothing is loaded from another site, so a text never tells others who
//! reads it.

use std::borrow::Cow;
use std::collections::{BTreeSet, HashMap, HashSet};
use std::hash::BuildHasher;
use std::sync::LazyLock;

use uuid::Uuid;

use super::{SCHEMES, TAGS};

/// What the address of a file inside a text starts with.
pub const FILE_SCHEME: &str = "kampus-file:";

/// The elements content keeps beside those of rich text.
const MORE_TAGS: &[&str] = &[
    "h2",
    "h3",
    "h4",
    "hr",
    "img",
    "video",
    "audio",
    "figure",
    "figcaption",
    "table",
    "caption",
    "thead",
    "tbody",
    "tr",
    "th",
    "td",
];

/// The elements that show a file.
const MEDIA: &[&str] = &["img", "video", "audio"];

/// The attributes of each element beside the address of a link.
const ATTRIBUTES: &[(&str, &[&str])] = &[
    ("a", &["href"]),
    ("img", &["src", "alt", "width"]),
    ("video", &["src", "title"]),
    ("audio", &["src", "title"]),
    ("th", &["colspan", "rowspan", "scope"]),
    ("td", &["colspan", "rowspan"]),
];

/// How many characters the text of an identifier has.
const ID_LENGTH: usize = 36;

/// The cleaner of content, built once.
static CLEANER: LazyLock<ammonia::Builder<'static>> = LazyLock::new(|| {
    let mut builder = ammonia::Builder::empty();
    builder
        .tags(TAGS.iter().chain(MORE_TAGS).copied().collect::<HashSet<_>>())
        .url_schemes(
            SCHEMES
                .iter()
                .copied()
                .chain(["kampus-file"])
                .collect::<HashSet<_>>(),
        )
        .link_rel(Some("noopener noreferrer nofollow"))
        .set_tag_attribute_value("video", "controls", "")
        .set_tag_attribute_value("audio", "controls", "")
        .attribute_filter(attribute)
        .strip_comments(true);
    for (tag, names) in ATTRIBUTES {
        builder.add_tag_attributes(tag, *names);
    }
    builder
});

/// The cleaner of content that leaves the campus, or the place that keeps its files.
static WITHOUT_FILES: LazyLock<ammonia::Builder<'static>> = LazyLock::new(|| {
    let mut builder = ammonia::Builder::empty();
    let more = MORE_TAGS.iter().filter(|tag| !MEDIA.contains(tag));
    builder
        .tags(TAGS.iter().chain(more).copied().collect::<HashSet<_>>())
        .url_schemes(SCHEMES.iter().copied().collect::<HashSet<_>>())
        .link_rel(Some("noopener noreferrer nofollow"))
        .attribute_filter(attribute)
        .strip_comments(true);
    for (tag, names) in ATTRIBUTES.iter().filter(|(tag, _)| !MEDIA.contains(tag)) {
        builder.add_tag_attributes(tag, *names);
    }
    builder
});

/// Keeps an attribute whose value means what it should: a source is a file of the campus, a size or a span is a small
/// number.
fn attribute<'v>(_tag: &str, name: &str, value: &'v str) -> Option<Cow<'v, str>> {
    let kept = match name {
        "src" => file_of(value).is_some(),
        "href" => !value.starts_with(FILE_SCHEME) || file_of(value).is_some(),
        "width" | "colspan" | "rowspan" => value.parse::<u16>().is_ok_and(|n| n > 0 && n <= 4000),
        "scope" => matches!(value, "col" | "row"),
        _ => true,
    };
    kept.then_some(Cow::Borrowed(value))
}

/// The file an address names, when it names one.
fn file_of(address: &str) -> Option<Uuid> {
    let id = address.strip_prefix(FILE_SCHEME)?;
    (id.len() == ID_LENGTH).then(|| id.parse().ok()).flatten()
}

/// Content as it may be stored and shown: only the elements of the format, sources that are files of the campus, links
/// to the web, to email or to those files, nothing that runs.
#[must_use]
pub fn sanitise(html: &str) -> String {
    CLEANER.clean(html).to_string()
}

/// The files a text names, once each.
#[must_use]
pub fn files(html: &str) -> BTreeSet<Uuid> {
    html.match_indices(FILE_SCHEME)
        .filter_map(|(at, _)| html.get(at..at + FILE_SCHEME.len() + ID_LENGTH))
        .filter_map(file_of)
        .collect()
}

/// A text with the files it names changed for others, as a copy of it needs; one that is not among them stays.
#[must_use]
pub fn with_files<S: BuildHasher>(html: &str, others: &HashMap<Uuid, Uuid, S>) -> String {
    others.iter().fold(html.to_owned(), |text, (from, to)| {
        text.replace(&format!("{FILE_SCHEME}{from}"), &format!("{FILE_SCHEME}{to}"))
    })
}

/// A text without the files it names, for where they do not go with it: neither the pictures, videos and sounds nor the
/// links to a file.
#[must_use]
pub fn without_files(html: &str) -> String {
    WITHOUT_FILES.clean(html).to_string()
}

/// Whether nothing would be read in a text: no words, and no picture, video or sound.
#[must_use]
pub fn is_empty(html: &str) -> bool {
    super::plain_of_rich(html).is_empty()
        && !["<img", "<video", "<audio", "<hr"]
            .iter()
            .any(|tag| html.contains(tag))
}
