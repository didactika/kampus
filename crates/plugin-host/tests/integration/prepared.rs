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

//! What the tests of the engine start from: the smallest manifests, and a plugin loaded on a campus in memory.

use std::collections::BTreeSet;
use std::sync::Arc;

use kampus_plugin_host::engine::Options;
use kampus_plugin_host::harness::Harness;
use kampus_plugin_host::{Capability, Host, Manifest, Plugin};

/// Leaves the address of a result that holds the text at an address.
pub(crate) fn answers(at: u32, length: u32) -> String {
    format!(
        "(i32.store8 (i32.const 1024) (i32.const 0)) (i32.store (i32.const 1028) (i32.const {at}))
         (i32.store (i32.const 1032) (i32.const {length})) (i32.const 1024)"
    )
}

/// The manifest of a widget with what a test adds.
pub(crate) fn widget_manifest(more: &str) -> Manifest {
    Manifest::parse(&format!(
        r#"{more}
        [plugin]
        id = "org.example.sample"
        type = "widget"
        name = "sample"
        version = "1.0.0"
        publisher = "org.example"
        sdk = "^1.0"
        license = "AGPL-3.0-or-later"
        summary = "A sample."

        [[widget.sizes]]
        page = "customise.dashboard"
        min = [2, 1]
        default = [4, 2]
        max = [12, 6]
        resize = "both""#
    ))
    .expect("the manifest is well written")
}

/// The manifest of a local plugin with what a test adds.
pub(crate) fn local_manifest(more: &str) -> Manifest {
    Manifest::parse(&format!(
        r#"{more}
        [plugin]
        id = "org.example.sample"
        type = "local"
        name = "sample"
        version = "1.0.0"
        publisher = "org.example"
        sdk = "^1.0"
        license = "AGPL-3.0-or-later"
        summary = "A sample.""#
    ))
    .expect("the manifest is well written")
}

/// A campus in memory with a host, and a plugin that was granted everything it asks for.
pub(crate) async fn loaded(
    manifest: Manifest,
    component: Vec<u8>,
    options: Options,
) -> (Arc<Harness>, Plugin) {
    let harness = Arc::new(Harness::new(manifest.schema()));
    let host = Host::new(harness.clone(), options).expect("the engine starts");
    let granted: BTreeSet<Capability> = manifest.requested().into_iter().collect();
    let plugin = host
        .load(manifest, component, granted)
        .await
        .expect("the plugin loads");
    (harness, plugin)
}
