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

//! What a converted plugin brings to the web client: its texts by language, the package of its type and its views, as
//! components of React made with the elements of the design system.

mod data;
mod jsx;
mod react;

use serde_json::json;

use super::text::sentence;
use super::{Options, Written, notice};
use crate::model::{Model, name};

/// Writes the texts and the views of a native plugin. A local one has no package of its own, so its views go beside it,
/// for the page that shows them.
pub(super) fn write(model: &Model, options: &Options, written: &mut Written) {
    strings(model, "web/strings", written);
    let head = notice::block(model, options);
    let views = react::write(model, &head);
    if model.identity.kind == "local" {
        for (file, text) in views {
            written.beside.add(format!("views/{file}"), text);
        }
        return;
    }
    package(model, written);
    let render = shown(model, &head, written);
    written
        .plugin
        .add("web/src/index.ts", index(model, &head, &render));
    for (file, text) in views {
        written.plugin.add(format!("web/src/views/{file}"), text);
    }
}

/// Writes the texts, a file for each language.
pub(super) fn strings(model: &Model, folder: &str, written: &mut Written) {
    for (language, texts) in &model.strings {
        let mut text = serde_json::to_string_pretty(texts).unwrap_or_default();
        text.push('\n');
        written.plugin.add(format!("{folder}/{language}.json"), text);
    }
}

/// The package of the plugin in the web client.
fn package(model: &Model, written: &mut Written) {
    let identity = &model.identity;
    let package = json!({
        "name": format!("@kampus/{}-{}", identity.kind, name::kebab(&identity.name)),
        "version": identity.version,
        "description": identity.summary,
        "license": identity.license,
        "private": true,
        "type": "module",
        "exports": { ".": "./src/index.ts" },
        "files": ["src", "strings"],
        "peerDependencies": {
            "@kampus/ui": "*",
            "@kampus/web": "*",
            "@mui/material": "*",
            "next": "*",
            "react": "*",
        },
    });
    let mut text = serde_json::to_string_pretty(&package).unwrap_or_default();
    text.push('\n');
    written.plugin.add("web/package.json", text);
}

/// The type of what a plugin gives the client, by its own type.
fn contract(kind: &str) -> (&'static str, &'static str) {
    match kind {
        "activity" => ("activity", "ActivityPlugin"),
        "outline" => ("outline", "OutlinePlugin"),
        _ => ("widget", "WidgetPlugin"),
    }
}

/// Writes what the plugin shows where its type puts it, until its data is read, and answers its name.
fn shown(model: &Model, head: &str, written: &mut Written) -> String {
    let identity = &model.identity;
    let component = name::pascal(&identity.component);
    let icon = match identity.kind {
        "outline" => "view_agenda",
        "activity" => "assignment",
        _ => "widgets",
    };
    let views: Vec<String> = model
        .views
        .iter()
        .map(|v| format!("`{}`", name::pascal(&v.name)))
        .collect();
    let left = if views.is_empty() {
        "It says what the plugin is until somebody writes what it shows.".to_owned()
    } else {
        format!(
            "It says what the plugin is until it reads its data and shows it with its views: {}.",
            views.join(", ")
        )
    };
    let text = format!(
        "{head}/** {} */\n\n\
         import Card from \"@mui/material/Card\";\n\
         import CardContent from \"@mui/material/CardContent\";\n\n\
         import {{ EmptyState, requestI18n }} from \"@kampus/web/host\";\n\n\
         /** {left} */\n\
         export async function {component}() {{\n  \
           const {{ t }} = await requestI18n();\n  \
           return (\n    \
             <Card>\n      \
               <CardContent>\n        \
                 <EmptyState icon=\"{icon}\" message={{t(\"{}.about\")}} />\n      \
               </CardContent>\n    \
             </Card>\n  \
           );\n\
         }}\n",
        sentence(&identity.summary),
        identity.component,
    );
    written.plugin.add(format!("web/src/{component}.tsx"), text);
    component
}

/// The file that gives the plugin to the client.
fn index(model: &Model, head: &str, render: &str) -> String {
    let (exported, contract) = contract(model.identity.kind);
    format!(
        "{head}/** What the plugin gives the web client: its code and how it renders. */\n\n\
         import type {{ {contract} }} from \"@kampus/web/host\";\n\n\
         import {{ {render} }} from \"./{render}\";\n\n\
         /** The {exported} of this plugin. */\n\
         export const {exported}: {contract} = {{ code: \"{}\", render: {render} }};\n",
        model.identity.component
    )
}
