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

//! The beat of the engine: while something runs, it makes every instance give way to others every few milliseconds, so
//! that a plugin that never ends neither keeps a processor nor outlives its time. It sleeps while nothing runs.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread::{self, Thread};
use std::time::Duration;

use kampus_common::{Error, Result};
use wasmtime::Engine;

/// How often an instance gives way.
const EVERY: Duration = Duration::from_millis(10);

/// The beat of an engine, which ends with the engine.
#[derive(Debug)]
pub(super) struct Beat {
    /// How many calls are running.
    running: Arc<AtomicUsize>,
    /// The thread that beats.
    thread: Thread,
}

/// A call that runs; the beat goes on while there is one.
#[derive(Debug)]
pub(super) struct Running(Arc<AtomicUsize>);

impl Drop for Running {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::AcqRel);
    }
}

impl Beat {
    /// Starts the beat of an engine.
    pub(super) fn start(engine: &Engine) -> Result<Self> {
        let running = Arc::new(AtomicUsize::new(0));
        let (seen, weak) = (Arc::clone(&running), engine.weak());
        let handle = thread::Builder::new()
            .name("plugin-beat".to_owned())
            .spawn(move || {
                loop {
                    let Some(engine) = weak.upgrade() else { return };
                    engine.increment_epoch();
                    drop(engine);
                    if seen.load(Ordering::Acquire) == 0 {
                        thread::park();
                    } else {
                        thread::sleep(EVERY);
                    }
                }
            })
            .map_err(|error| Error::internal("plugins.engine").with_source(error))?;
        Ok(Self {
            running,
            thread: handle.thread().clone(),
        })
    }

    /// Notes that a call runs.
    pub(super) fn run(&self) -> Running {
        if self.running.fetch_add(1, Ordering::AcqRel) == 0 {
            self.thread.unpark();
        }
        Running(Arc::clone(&self.running))
    }
}

impl Drop for Beat {
    fn drop(&mut self) {
        self.thread.unpark();
    }
}
