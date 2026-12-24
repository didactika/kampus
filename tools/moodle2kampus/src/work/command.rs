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
// @package   tools/moodle2kampus
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The programs a person names: an assistant and what checks its answers.

use std::io::{Read, Write as _};
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{self, Receiver};
use std::thread;
use std::time::{Duration, Instant};

use crate::failure::{Failure, Result};

/// How often a program that runs is looked at.
const LOOK: Duration = Duration::from_millis(50);

/// How long what a program wrote is waited for after it ends.
const LAST_WORDS: Duration = Duration::from_secs(5);

/// The most characters of what a program wrote that are told.
const MOST: usize = 12_000;

/// What a program did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Ran {
    /// Whether it ended well.
    pub(super) well: bool,
    /// What it answered.
    pub(super) answer: String,
    /// What it said besides, or why it did not end.
    pub(super) said: String,
}

impl Ran {
    /// The end of all it wrote.
    pub(super) fn told(&self) -> String {
        let all = format!("{}\n{}", self.answer.trim_end(), self.said.trim_end());
        let all = all.trim();
        let over = all.chars().count().saturating_sub(MOST);
        all.chars().skip(over).collect()
    }
}

/// Runs a command of the shell in a folder, with a text in its standard input, for at most some time.
///
/// # Errors
///
/// When there is no shell.
pub(super) fn run(command: &str, folder: &Path, input: &str, limit: Duration) -> Result<Ran> {
    let mut shell = Command::new("sh");
    shell
        .args(["-c", command])
        .current_dir(folder)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    #[cfg(unix)]
    std::os::unix::process::CommandExt::process_group(&mut shell, 0);
    let mut child = shell
        .spawn()
        .map_err(|e| Failure::at("sh, which runs the commands", e))?;
    if let Some(mut pipe) = child.stdin.take() {
        let input = input.to_owned();
        thread::spawn(move || drop(pipe.write_all(input.as_bytes())));
    }
    let answer = child.stdout.take().map(gathered);
    let said = child.stderr.take().map(gathered);
    let ends = Instant::now() + limit;
    let status = loop {
        if let Some(status) = child.try_wait().map_err(|e| Failure::at(command, e))? {
            break Some(status);
        }
        if Instant::now() >= ends {
            stop(&mut child);
            break None;
        }
        thread::sleep(LOOK);
    };
    let words = |from: Option<Receiver<Vec<u8>>>| {
        let bytes = from
            .and_then(|r| r.recv_timeout(LAST_WORDS).ok())
            .unwrap_or_default();
        String::from_utf8_lossy(&bytes).replace("\r\n", "\n")
    };
    let (answer, mut said) = (words(answer), words(said));
    if status.is_none() {
        said = format!("{said}\nIt did not end in {} seconds.", limit.as_secs());
    }
    Ok(Ran {
        well: status.is_some_and(|s| s.success()),
        answer,
        said,
    })
}

/// Reads all a program writes while it runs.
fn gathered(mut from: impl Read + Send + 'static) -> Receiver<Vec<u8>> {
    let (sender, receiver) = mpsc::channel();
    thread::spawn(move || {
        let mut bytes = Vec::new();
        let _ = from.read_to_end(&mut bytes);
        let _ = sender.send(bytes);
    });
    receiver
}

/// Stops a program and those it started.
fn stop(child: &mut Child) {
    if cfg!(unix) {
        let group = format!("kill -s KILL -- -{}", child.id());
        let _ = Command::new("sh")
            .args(["-c", &group])
            .stderr(Stdio::null())
            .status();
    }
    let _ = child.kill();
    let _ = child.wait();
}
