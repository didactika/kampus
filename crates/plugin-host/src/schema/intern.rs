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

//! Texts and lists that live as long as the process. What a module declares is written in the build and lives for ever;
//! what an installed plugin declares is read from its manifest, and is kept the same way, once for each different text,
//! so that both are the same kind of thing for whoever reads them. A process keeps as much as the manifests of the
//! versions it loaded, which it reads once each.

use std::collections::BTreeSet;
use std::sync::{Mutex, PoisonError};

/// The texts kept.
static KEPT: Mutex<BTreeSet<&'static str>> = Mutex::new(BTreeSet::new());

/// A text that lives as long as the process.
pub fn text(text: &str) -> &'static str {
    let mut kept = KEPT.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(found) = kept.get(text) {
        return found;
    }
    let forever: &'static str = Box::leak(text.to_owned().into_boxed_str());
    kept.insert(forever);
    forever
}

/// A list that lives as long as the process.
pub fn list<T>(items: impl IntoIterator<Item = T>) -> &'static [T] {
    let items: Vec<T> = items.into_iter().collect();
    if items.is_empty() {
        return &[];
    }
    Box::leak(items.into_boxed_slice())
}

/// A list of texts that lives as long as the process.
pub fn texts<S: AsRef<str>>(items: impl IntoIterator<Item = S>) -> &'static [&'static str] {
    list(items.into_iter().map(|item| text(item.as_ref())))
}
