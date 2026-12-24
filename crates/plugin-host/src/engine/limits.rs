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

//! How much a plugin may use in one call. A call that goes past any of it ends there, and what it had not written is
//! not written.

use std::time::Duration;

use wasmtime::ResourceLimiter;

/// The largest component, in bytes.
pub const MAX_COMPONENT: usize = 10 * 1024 * 1024;

/// How much memory all the memories of one instance take at most, whatever the limits of a call say.
pub(super) const MAX_MEMORY: usize = 64 * 1024 * 1024;

/// How many elements all the tables of one instance hold at most.
const MAX_TABLE: usize = 100_000;

/// How much a plugin may use in one call.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limits {
    /// How much it computes: about one for each instruction.
    pub fuel: u64,
    /// How long it takes, with the time it waits for the campus.
    pub time: Duration,
    /// How much memory it takes, in bytes: at most 64 MiB.
    pub memory: usize,
    /// The largest answer, in bytes.
    pub answer: usize,
    /// How many times it asks the campus for something.
    pub calls: u32,
    /// How many requests it sends to the internet.
    pub requests: u32,
}

impl Limits {
    /// The limits while someone waits for a page.
    pub const PAGE: Self = Self {
        fuel: 1_000_000_000,
        time: Duration::from_secs(5),
        memory: MAX_MEMORY,
        answer: 512 * 1024,
        calls: 200,
        requests: 5,
    };

    /// The limits of a job, an event or a change of version, which nobody waits for.
    pub const BACKGROUND: Self = Self {
        fuel: 50_000_000_000,
        time: Duration::from_mins(1),
        memory: MAX_MEMORY,
        answer: 512 * 1024,
        calls: 5000,
        requests: 50,
    };
}

/// Counts the memory of every memory and table of an instance together, and says no past the limit.
#[derive(Debug)]
pub(super) struct Meter {
    /// How much memory it may take, in bytes.
    limit: usize,
    /// How much it took.
    memory: usize,
    /// How many elements its tables hold.
    elements: usize,
    /// Whether it asked for more than it may.
    pub(super) refused: bool,
}

impl Meter {
    /// One that lets take so many bytes.
    pub(super) fn new(limit: usize) -> Self {
        Self {
            limit: limit.min(MAX_MEMORY),
            memory: 0,
            elements: 0,
            refused: false,
        }
    }
}

impl ResourceLimiter for Meter {
    fn memory_growing(&mut self, current: usize, desired: usize, _: Option<usize>) -> wasmtime::Result<bool> {
        let after = self.memory.saturating_sub(current).saturating_add(desired);
        if after > self.limit {
            self.refused = true;
            return Ok(false);
        }
        self.memory = after;
        Ok(true)
    }

    fn table_growing(&mut self, current: usize, desired: usize, _: Option<usize>) -> wasmtime::Result<bool> {
        let after = self.elements.saturating_sub(current).saturating_add(desired);
        if after > MAX_TABLE {
            self.refused = true;
            return Ok(false);
        }
        self.elements = after;
        Ok(true)
    }

    fn instances(&self) -> usize {
        16
    }

    fn tables(&self) -> usize {
        8
    }

    fn memories(&self) -> usize {
        1
    }
}
