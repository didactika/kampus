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
// @package   kampus-plugin-host
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! What a plugin may ask of the campus beyond its own context: each capability opens one interface, or one host of the
//! internet, and has the risk an administrator reads before granting it.

use std::fmt;
use std::str::FromStr;

use kampus_common::{Error, FieldError};

/// The start of the capability to reach a host of the internet.
const HTTP: &str = "http:";

/// Something a plugin may do once the campus grants it.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Capability {
    /// Keeping data in tables of its own.
    Storage,
    /// Publishing the events it declares.
    Events,
    /// Running the jobs it declares.
    Jobs,
    /// Learning of the events it says it listens to, as they happen in the campus.
    Listen,
    /// Keeping files of its own.
    Files,
    /// Reading courses as the person sees them.
    ReadCourses,
    /// Reading the names of people as the person sees them.
    ReadPeople,
    /// Sending requests to a host of the internet.
    Http(String),
}

/// How much an administrator should think before granting something.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CapabilityRisk {
    /// It touches only what is of the plugin.
    Low,
    /// It reads what is of the campus.
    Medium,
    /// It reads personal data, or takes data out of the campus.
    High,
}

impl CapabilityRisk {
    /// The risk as stored.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Low => "low",
            Self::Medium => "medium",
            Self::High => "high",
        }
    }
}

impl Capability {
    /// How much an administrator should think before granting it.
    #[must_use]
    pub const fn risk(&self) -> CapabilityRisk {
        match self {
            Self::Storage | Self::Events | Self::Jobs => CapabilityRisk::Low,
            Self::Listen | Self::Files | Self::ReadCourses => CapabilityRisk::Medium,
            Self::ReadPeople | Self::Http(_) => CapabilityRisk::High,
        }
    }

    /// The interface it opens, as `wit/kampus.wit` names it.
    #[must_use]
    pub const fn interface(&self) -> &'static str {
        match self {
            Self::Storage => "storage",
            Self::Events => "events",
            Self::Jobs => "jobs",
            Self::Listen => "listener",
            Self::Files => "files",
            Self::ReadCourses => "courses",
            Self::ReadPeople => "people",
            Self::Http(_) => "http",
        }
    }
}

impl fmt::Display for Capability {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Storage => f.write_str("storage"),
            Self::Events => f.write_str("events"),
            Self::Jobs => f.write_str("jobs"),
            Self::Listen => f.write_str("listen"),
            Self::Files => f.write_str("files"),
            Self::ReadCourses => f.write_str("read:courses"),
            Self::ReadPeople => f.write_str("read:people"),
            Self::Http(host) => write!(f, "{HTTP}{host}"),
        }
    }
}

impl FromStr for Capability {
    type Err = Error;

    fn from_str(text: &str) -> Result<Self, Error> {
        let unknown = |rule: &str| {
            Error::validation(
                "plugins.capability_unknown",
                vec![FieldError::new(format!("capabilities.{text}"), rule)],
            )
        };
        Ok(match text {
            "storage" => Self::Storage,
            "events" => Self::Events,
            "jobs" => Self::Jobs,
            "listen" => Self::Listen,
            "files" => Self::Files,
            "read:courses" => Self::ReadCourses,
            "read:people" => Self::ReadPeople,
            _ => {
                let host = text.strip_prefix(HTTP).ok_or_else(|| unknown("one_of"))?;
                if !is_public_name(host) {
                    return Err(unknown("host"));
                }
                Self::Http(host.to_owned())
            }
        })
    }
}

/// Whether a text is the name of a host of the internet, written whole: at least two labels in lower case, the last of
/// them of letters, so that it is never an address, and none of the names a network keeps for itself.
#[must_use]
pub fn is_public_name(host: &str) -> bool {
    /// The last labels that never lead to the internet.
    const INNER: [&str; 11] = [
        "localhost",
        "local",
        "internal",
        "intranet",
        "lan",
        "home",
        "corp",
        "private",
        "test",
        "invalid",
        "arpa",
    ];
    let labels: Vec<&str> = host.split('.').collect();
    let label = |l: &&str| {
        (1..=63).contains(&l.len())
            && !l.starts_with('-')
            && !l.ends_with('-')
            && l.bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
    };
    let last = labels.last().copied().unwrap_or_default();
    host.len() <= 253
        && labels.len() >= 2
        && labels.iter().all(label)
        && (last.starts_with("xn--") || last.bytes().all(|b| b.is_ascii_lowercase()))
        && !INNER.contains(&last)
}
