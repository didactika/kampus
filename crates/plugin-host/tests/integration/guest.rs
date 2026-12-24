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

//! Components written by hand, to do exactly what a test needs, also what no honest plugin would.

use std::collections::BTreeSet;
use std::path::Path;
use std::sync::Arc;

use kampus_plugin_host::engine::{Call, Options};
use kampus_plugin_host::harness::Harness;
use kampus_plugin_host::{Capability, Host, Manifest, Plugin};
use time::OffsetDateTime;
use uuid::Uuid;
use wit_component::{ComponentEncoder, StringEncoding, embed_component_metadata};
use wit_parser::Resolve;

/// The world of a widget.
pub(crate) const WIDGET: &str = "widget-plugin";

/// The world of a local plugin.
pub(crate) const LOCAL: &str = "local-plugin";

/// What a hand-written component does.
#[derive(Default)]
pub(crate) struct Guest<'t> {
    /// Its imports, as WebAssembly text.
    pub(crate) imports: &'t str,
    /// The texts and globals it keeps, as WebAssembly text.
    pub(crate) data: &'t str,
    /// What rendering does: it leaves the address of its result.
    pub(crate) render: &'t str,
    /// What acting does.
    pub(crate) act: &'t str,
    /// What a job does.
    pub(crate) run: &'t str,
}

/// Leaves the address of a result that holds the text at an address.
pub(crate) fn answers(at: u32, length: u32) -> String {
    format!(
        "(i32.store8 (i32.const 1024) (i32.const 0)) (i32.store (i32.const 1028) (i32.const {at}))
         (i32.store (i32.const 1032) (i32.const {length})) (i32.const 1024)"
    )
}

impl Guest<'_> {
    /// The core module, with everything its world answers.
    fn text(&self, world: &str) -> String {
        let done = "(i32.store8 (i32.const 1024) (i32.const 0)) (i32.const 1024)";
        let or = |body: &str| {
            if body.is_empty() {
                "unreachable".to_owned()
            } else {
                body.to_owned()
            }
        };
        let (render, act) = (or(self.render), or(self.act));
        let run = if self.run.is_empty() { done } else { self.run };
        let of_type = if world == WIDGET {
            format!(
                r#"(func (export "kampus:plugin/widget@1.0.0#render") (param i32 i32 i32 i32 i32 i32) (result i32) {render})
                   (func (export "kampus:plugin/widget@1.0.0#act")
                     (param i32 i32 i32 i32 i32 i32 i32 i32 i32 i32) (result i32) {act})"#
            )
        } else {
            format!(
                r#"(func (export "kampus:plugin/pages@1.0.0#render") (param i32 i32 i32 i32 i32 i32) (result i32) {render})
                   (func (export "kampus:plugin/pages@1.0.0#act")
                     (param i32 i32 i32 i32 i32 i32 i32 i32 i32 i32) (result i32) {act})"#
            )
        };
        format!(
            r#"(module
                 {imports}
                 (memory (export "memory") 2)
                 (global $free (mut i32) (i32.const 65536))
                 {data}
                 (func $cabi_realloc (export "cabi_realloc") (param $old i32) (param $was i32) (param $align i32)
                   (param $size i32) (result i32) (local $at i32)
                   (local.set $at (i32.and (i32.add (global.get $free) (i32.const 7)) (i32.const -8)))
                   (global.set $free (i32.add (local.get $at) (local.get $size)))
                   (loop $more
                     (if (i32.gt_u (global.get $free) (i32.mul (memory.size) (i32.const 65536)))
                       (then (if (i32.eq (memory.grow (i32.const 1)) (i32.const -1)) (then unreachable)) (br $more))))
                   (local.get $at))
                 (func (export "kampus:plugin/lifecycle@1.0.0#installed") (result i32) {done})
                 (func (export "kampus:plugin/lifecycle@1.0.0#upgraded") (param i32 i32) (result i32) {done})
                 (func (export "kampus:plugin/listener@1.0.0#handle")
                   (param i32 i32 i32 i32 i32 i32 i32 i32 i32 i32 i32 i32 i32 i32) (result i32) {done})
                 (func (export "kampus:plugin/worker@1.0.0#run") (param i32 i32 i32 i32) (result i32) {run})
                 {of_type})"#,
            imports = self.imports,
            data = self.data,
        )
    }

    /// The component of its world.
    pub(crate) fn component(&self, world: &str) -> Vec<u8> {
        let mut resolve = Resolve::default();
        let wit = Path::new(env!("CARGO_MANIFEST_DIR")).join("../plugin-host/wit");
        let (package, _) = resolve.push_dir(wit).expect("the interfaces are read");
        let world = resolve
            .select_world(&[package], Some(world))
            .expect("the world exists");
        let mut module =
            wat::parse_str(self.text(world_name(&resolve, world))).expect("the module is well written");
        embed_component_metadata(&mut module, &resolve, world, StringEncoding::UTF8, false)
            .expect("the module fits");
        ComponentEncoder::default()
            .module(&module)
            .expect("the module is read")
            .validate(true)
            .encode()
            .expect("the component is written")
    }
}

/// The name of a world.
fn world_name(resolve: &Resolve, world: wit_parser::WorldId) -> &str {
    &resolve.worlds[world].name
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
        page = "dashboard"
        min = [2, 1]
        default = [4, 2]
        max = [12, 6]"#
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

/// A call of nobody, in Spanish.
pub(crate) fn call() -> Call {
    Call {
        account: None,
        viewing: None,
        campus: None,
        scope: Some(Uuid::now_v7()),
        language: "es".to_owned(),
        time_zone: "Atlantic/Canary".to_owned(),
        now: OffsetDateTime::now_utc(),
        request_id: "a-request".to_owned(),
        cause: None,
    }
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
