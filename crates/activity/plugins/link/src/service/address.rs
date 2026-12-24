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

//! Which addresses a link may have: those of a site, a mail or a telephone. Any other, such as one that runs a script
//! in the page of whoever presses it, is refused when it is written and never given to anybody.

use kampus_activity::{ActivityFuture, ModuleChange};
use kampus_common::{Error, FieldError};
use url::Url;

use crate::settings::activities::ADDRESS;

/// The schemes a link may have.
const SCHEMES: &[&str] = &["https", "http", "mailto", "tel"];

/// An address that may be given to people; none for one of another kind, or that is not one. One without a scheme is of
/// a site.
#[must_use]
pub fn safe(text: &str) -> Option<Url> {
    let text = text.trim();
    let url = match Url::parse(text) {
        Err(url::ParseError::RelativeUrlWithoutBase) if text.contains('.') && !text.starts_with('/') => {
            Url::parse(&format!("https://{text}"))
        }
        // An address without a scheme and with a port reads as a scheme with the name of the site.
        Ok(url) if url.scheme().contains('.') => Url::parse(&format!("https://{text}")),
        read => read,
    }
    .ok()?;
    let carries = url.password().is_some() || !url.username().is_empty();
    (SCHEMES.contains(&url.scheme()) && !carries).then_some(url)
}

/// Refuses a link without an address, or with one that is not safe.
pub(crate) fn check(ModuleChange { settings, .. }: ModuleChange<'_>) -> ActivityFuture<'_, ()> {
    let address = settings.get(ADDRESS).and_then(|v| v.as_str()).unwrap_or_default();
    let rule = if address.trim().is_empty() {
        Some("required")
    } else if safe(address).is_none() {
        Some("url")
    } else {
        None
    };
    Box::pin(async move {
        rule.map_or(Ok(()), |rule| {
            Err(Error::validation(
                "activity_link.address_invalid",
                vec![FieldError::new(format!("settings.{ADDRESS}"), rule)],
            ))
        })
    })
}
