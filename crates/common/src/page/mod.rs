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
// ------------------------------------------------------------------------------

//! Cursor pagination: lists are read page by page with an opaque cursor, 50 items by default
//! and 200 at most.

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use serde::{Serialize, Serializer};

use crate::{Day, Error, FieldError, Result, Timestamp};

/// The number of items of a page when the caller does not ask for one.
pub const DEFAULT_LIMIT: u32 = 50;

/// The largest page a caller may ask for.
pub const MAX_LIMIT: u32 = 200;

/// An opaque position in a list, produced by the module that reads the list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cursor(Vec<u8>);

impl Cursor {
    /// Wraps the position a module encoded (for example the sort key and the id of the last item).
    #[must_use]
    pub const fn from_bytes(bytes: Vec<u8>) -> Self {
        Self(bytes)
    }

    /// The position, for the module that produced it.
    #[must_use]
    pub fn as_bytes(&self) -> &[u8] {
        &self.0
    }

    /// The position of an item in a list ordered by an instant and then by id.
    #[must_use]
    pub fn at_instant(at: Timestamp, id: uuid::Uuid) -> Self {
        let mut bytes = at
            .as_offset_date_time()
            .unix_timestamp_nanos()
            .to_be_bytes()
            .to_vec();
        bytes.extend_from_slice(id.as_bytes());
        Self(bytes)
    }

    /// The instant and the id of the position [`Cursor::at_instant`] made.
    ///
    /// # Errors
    ///
    /// A `validation` error on the field `after` when it is the position of another list.
    pub fn instant(&self) -> Result<(Timestamp, uuid::Uuid)> {
        let wrong = || Error::validation("common.page_invalid", vec![FieldError::new("after", "cursor")]);
        let (at, id) = self.0.split_at_checked(16).ok_or_else(wrong)?;
        let nanos = i128::from_be_bytes(at.try_into().map_err(|_| wrong())?);
        Ok((
            Timestamp::from_offset_date_time(
                time::OffsetDateTime::from_unix_timestamp_nanos(nanos).map_err(|_| wrong())?,
            ),
            uuid::Uuid::from_slice(id).map_err(|_| wrong())?,
        ))
    }

    /// The position of a day in a list with one item for each.
    #[must_use]
    pub fn at_day(day: Day) -> Self {
        Self(day.to_string().into_bytes())
    }

    /// The day of the position [`Cursor::at_day`] made.
    ///
    /// # Errors
    ///
    /// A `validation` error on the field `after` when it is the position of another list.
    pub fn day(&self) -> Result<Day> {
        std::str::from_utf8(&self.0)
            .ok()
            .and_then(|text| text.parse().ok())
            .ok_or_else(|| Error::validation("common.page_invalid", vec![FieldError::new("after", "cursor")]))
    }

    /// The text form that travels in `after` and `next`.
    #[must_use]
    pub fn encode(&self) -> String {
        URL_SAFE_NO_PAD.encode(&self.0)
    }

    /// Reads the text form back.
    ///
    /// # Errors
    ///
    /// A `validation` error on the field `after` when the text is not a cursor.
    pub fn decode(text: &str) -> Result<Self> {
        URL_SAFE_NO_PAD
            .decode(text)
            .ok()
            .filter(|bytes| !bytes.is_empty())
            .map(Self)
            .ok_or_else(|| Error::validation("common.page_invalid", vec![FieldError::new("after", "cursor")]))
    }
}

impl Serialize for Cursor {
    fn serialize<S: Serializer>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.encode())
    }
}

impl schemars::JsonSchema for Cursor {
    fn inline_schema() -> bool {
        true
    }

    fn schema_name() -> std::borrow::Cow<'static, str> {
        "Cursor".into()
    }

    fn json_schema(_: &mut schemars::SchemaGenerator) -> schemars::Schema {
        schemars::json_schema!({
            "type": "string",
            "description": "An opaque cursor: pass it as `after` to read the next page."
        })
    }
}

/// A request for one page of a list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PageRequest {
    /// How many items the page holds.
    limit: u32,
    /// Where the page starts, after the last item of the previous page.
    after: Option<Cursor>,
}

impl PageRequest {
    /// Builds a page request from the query parameters `limit` and `after`.
    ///
    /// # Errors
    ///
    /// A `validation` error listing every invalid parameter.
    pub fn new(limit: Option<u32>, after: Option<&str>) -> Result<Self> {
        let mut fields = Vec::new();
        let limit = limit.unwrap_or(DEFAULT_LIMIT);
        if !(1..=MAX_LIMIT).contains(&limit) {
            fields.push(FieldError::new("limit", "range"));
        }
        let after = match after.map(Cursor::decode).transpose() {
            Ok(after) => after,
            Err(error) => {
                fields.extend_from_slice(error.fields());
                None
            }
        };
        if fields.is_empty() {
            Ok(Self { limit, after })
        } else {
            Err(Error::validation("common.page_invalid", fields).with_param("max", MAX_LIMIT.to_string()))
        }
    }

    /// The first page, of at most so many items.
    #[must_use]
    pub const fn first(limit: u32) -> Self {
        let limit = if limit > MAX_LIMIT { MAX_LIMIT } else { limit };
        Self { limit, after: None }
    }

    /// Everything in one page, for what is made of a whole list, such as a file with it; a caller never asks for it.
    #[must_use]
    pub const fn whole() -> Self {
        Self {
            limit: u32::MAX,
            after: None,
        }
    }

    /// How many items the page holds.
    #[must_use]
    pub const fn limit(&self) -> u32 {
        self.limit
    }

    /// Where the page starts, if it is not the first one.
    #[must_use]
    pub const fn after(&self) -> Option<&Cursor> {
        self.after.as_ref()
    }
}

impl<T> Page<T> {
    /// The page of some rows read with one more than its limit, which tells that there is a next page; `place` is the
    /// position of a row and `item` what is told of it.
    ///
    /// # Errors
    ///
    /// Those of `item`.
    pub fn read<R>(
        rows: &[R],
        limit: u32,
        place: impl Fn(&R) -> Cursor,
        item: impl Fn(&R) -> Result<T>,
    ) -> Result<Self> {
        let limit = usize::try_from(limit).unwrap_or(usize::MAX);
        Ok(Self {
            next: rows
                .get(limit.saturating_sub(1))
                .filter(|_| rows.len() > limit)
                .map(place),
            items: rows.iter().take(limit).map(item).collect::<Result<_>>()?,
        })
    }
}

impl Default for PageRequest {
    fn default() -> Self {
        Self {
            limit: DEFAULT_LIMIT,
            after: None,
        }
    }
}

/// One page of a list, with the cursor of the next page when there is one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
#[schemars(rename = "PageOf{T}")]
pub struct Page<T> {
    /// The items of the page.
    pub items: Vec<T>,
    /// The cursor of the next page, absent on the last page.
    pub next: Option<Cursor>,
}
