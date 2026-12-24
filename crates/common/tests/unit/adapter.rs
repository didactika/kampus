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

//! Tests of `kampus-common`: adapter.

use std::sync::Arc;

use kampus_common::adapter::{Adapter, AdapterOption, AdapterSettings, OptionKind, open};
use kampus_common::component::Manifest;

/// The port of these tests.
trait Bell: Send + Sync {
    /// How it sounds.
    fn sound(&self) -> String;
}

/// A bell that sounds as its adapter says.
struct Sound(String);

impl Bell for Sound {
    fn sound(&self) -> String {
        self.0.clone()
    }
}

/// The adapters of the port.
const ADAPTERS: &[Adapter<dyn Bell>] = &[
    Adapter::new(Manifest::DEFAULTS, &["memory"], |_| {
        Box::pin(async { Ok(Arc::new(Sound("quiet".to_owned())) as Arc<dyn Bell>) })
    }),
    Adapter::new(Manifest::DEFAULTS, &["brass", "bronze"], |settings| {
        Box::pin(async move {
            let sound = settings.option("tone").unwrap_or("deep").to_owned();
            Ok(Arc::new(Sound(sound)) as Arc<dyn Bell>)
        })
    })
    .with_options(&[AdapterOption::new("tone", OptionKind::Text, "Its tone").required()]),
];

#[tokio::test]
async fn the_scheme_chooses_the_adapter_which_receives_its_options() {
    let settings = AdapterSettings {
        url: "Bronze://tower:6379".into(),
        options: [("tone".to_owned(), "high".to_owned())].into(),
        ..AdapterSettings::default()
    };
    assert_eq!(settings.location(), "tower:6379");
    let bell = open(ADAPTERS, settings, "bell").await.unwrap();
    assert_eq!(bell.sound(), "high");
}

#[tokio::test]
async fn a_scheme_nobody_serves_is_refused_with_those_of_the_build() {
    let unknown = AdapterSettings {
        url: "glass://x".into(),
        ..AdapterSettings::default()
    };
    let error = open(ADAPTERS, unknown, "bell").await.err().unwrap();
    assert_eq!(error.code(), "bell.adapter_unknown");
    assert!(error.to_string().contains("known=memory, brass, bronze"));
    assert!(AdapterSettings::default().scheme().is_err());
}

#[test]
fn an_adapter_registers_what_it_serves_and_takes() {
    let registration = ADAPTERS[1].registration("bell");
    assert_eq!(registration.port, "bell");
    assert_eq!(registration.schemes, ["brass", "bronze"]);
    assert!(registration.options[0].required);
    assert_eq!(ADAPTERS[0].registration("bell").options, []);
}
