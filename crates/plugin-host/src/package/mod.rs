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

//! The package a plugin is installed from, `<name>-<version>.kplugin`: a zip archive with the manifest, the component,
//! the texts, the icons and the signature of its publisher. It was made by somebody else, so it is read in memory and
//! by name: only files with a known name are taken, each one within its size and all of them within one, and nothing is
//! ever written to a disk.

pub mod icon;
mod signature;

use std::collections::BTreeMap;
use std::io::{Cursor, Read, Write};

use kampus_common::{Error, FieldError, Result};
use sha2::{Digest, Sha256};
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

use crate::engine::limits::MAX_COMPONENT;
use crate::manifest::{self, Manifest, is_name};
use icon::Icon;
pub use signature::{PublisherKey, SIGNATURE, Signature, generate_key};

/// The component in a package.
pub const COMPONENT: &str = "component.wasm";

/// The icon of the plugin among its icons.
pub const PLUGIN_ICON: &str = "plugin";

/// The largest package, in bytes.
pub const MAX_PACKAGE: usize = MAX_COMPONENT + 1024 * 1024;

/// The most files of a package.
const MAX_FILES: usize = 200;

/// The largest file of texts, in bytes.
const MAX_TEXTS: usize = 256 * 1024;

/// The most texts of a language.
const MAX_KEYS: usize = 2_000;

/// The longest text, in characters.
const MAX_TEXT: usize = 5_000;

/// The largest icon, in bytes.
const MAX_ICON: usize = 16 * 1024;

/// Everything of a package together, once expanded, in bytes.
const MAX_EXPANDED: usize = MAX_COMPONENT + 4 * 1024 * 1024;

/// The texts of a plugin, by language and key.
pub type Texts = BTreeMap<String, BTreeMap<String, String>>;

/// What a package holds, checked file by file.
#[derive(Debug, Clone)]
pub struct Package {
    /// What the plugin says about itself.
    pub manifest: Manifest,
    /// Its component, which nothing has read yet.
    pub component: Vec<u8>,
    /// Its texts, by language and key.
    pub texts: Texts,
    /// Its icons, by name.
    pub icons: BTreeMap<String, Icon>,
    /// The digest of everything above.
    pub digest: [u8; 32],
    /// Who signed it; none when nobody did.
    pub signature: Option<Signature>,
}

/// The error of a package that is not right.
fn invalid(file: &str, rule: &str) -> Error {
    Error::validation("plugins.package_invalid", vec![FieldError::new(file, rule)])
}

/// How large the file with a name may be; none for a name a package has nothing to do with.
fn largest(name: &str) -> Option<usize> {
    match name {
        manifest::FILE => Some(manifest::MAX_BYTES),
        COMPONENT => Some(MAX_COMPONENT),
        SIGNATURE => Some(1024),
        _ => {
            let (folder, file) = name.split_once('/')?;
            match folder {
                "strings" => is_language(file.strip_suffix(".json")?).then_some(MAX_TEXTS),
                "icons" => is_name(file.strip_suffix(".svg")?).then_some(MAX_ICON),
                _ => None,
            }
        }
    }
}

/// Whether a text is a language as the campus names them: `en`, `es-MX`.
fn is_language(text: &str) -> bool {
    let mut parts = text.split('-');
    let base = parts.next().unwrap_or_default();
    let region = parts.next();
    (2..=3).contains(&base.len())
        && base.bytes().all(|b| b.is_ascii_lowercase())
        && region.is_none_or(|r| (2..=4).contains(&r.len()) && r.bytes().all(|b| b.is_ascii_alphanumeric()))
        && parts.next().is_none()
}

/// The files of an archive, by name.
fn files(archive: &[u8]) -> Result<BTreeMap<String, Vec<u8>>> {
    if archive.len() > MAX_PACKAGE {
        return Err(invalid("package", "length"));
    }
    let mut zip = ZipArchive::new(Cursor::new(archive)).map_err(|_| invalid("package", "format"))?;
    if zip.len() > MAX_FILES {
        return Err(invalid("package", "count"));
    }
    let mut files = BTreeMap::new();
    let mut room = MAX_EXPANDED;
    for at in 0..zip.len() {
        let mut file = zip.by_index(at).map_err(|_| invalid("package", "format"))?;
        let name = file
            .name()
            .map_err(|_| invalid("package", "format"))?
            .into_owned();
        if matches!(name.as_str(), "strings/" | "icons/") {
            continue;
        }
        let shown: String = name.chars().filter(|c| !c.is_control()).take(100).collect();
        let largest = largest(&name)
            .filter(|_| file.is_file())
            .ok_or_else(|| invalid(&shown, "one_of"))?
            .min(room);
        let mut content = Vec::new();
        (&mut file)
            .take(largest as u64 + 1)
            .read_to_end(&mut content)
            .map_err(|_| invalid(&shown, "format"))?;
        if content.len() > largest {
            return Err(invalid(&shown, "length"));
        }
        room -= content.len();
        if files.insert(name, content).is_some() {
            return Err(invalid(&shown, "unique"));
        }
    }
    Ok(files)
}

/// What a signature signs: the name of the format and, for each file but the signature, its digest and its name, in the
/// order of the names. It names everything a package gives and nothing of how the archive is written.
fn statement(files: &BTreeMap<String, Vec<u8>>) -> Vec<u8> {
    let mut statement = b"kampus-plugin 1\n".to_vec();
    for (name, content) in files.iter().filter(|(name, _)| *name != SIGNATURE) {
        for byte in Sha256::digest(content) {
            statement.extend_from_slice(format!("{byte:02x}").as_bytes());
        }
        statement.extend_from_slice(format!(" {name}\n").as_bytes());
    }
    statement
}

/// The texts of a language, which are texts and nothing else, each named by the plugin: `<component>.<name>`.
fn texts(name: &str, content: &[u8], component: &str) -> Result<BTreeMap<String, String>> {
    let texts: BTreeMap<String, String> =
        serde_json::from_slice(content).map_err(|_| invalid(name, "format"))?;
    let own = format!("{component}.");
    let sound = texts.len() <= MAX_KEYS
        && texts.iter().all(|(key, text)| {
            key.len() <= 200
                && key.starts_with(&own)
                && key
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
                && text.chars().count() <= MAX_TEXT
        });
    if sound {
        Ok(texts)
    } else {
        Err(invalid(name, "texts"))
    }
}

impl Package {
    /// Reads a package and checks everything it holds but the component, which only the engine understands. A signature
    /// that is there is checked; whether the campus knows its key is for the campus to say.
    ///
    /// # Errors
    ///
    /// `validation`: `plugins.package_invalid` naming the file that is not right, `plugins.manifest_invalid` naming what
    /// is not right of the manifest, and `plugins.signature_invalid` for a signature that is not of this package.
    pub fn read(archive: &[u8]) -> Result<Self> {
        let mut files = files(archive)?;
        let statement = statement(&files);
        let signature = files
            .remove(SIGNATURE)
            .map(|file| Signature::read(&file, &statement))
            .transpose()?;
        let manifest = files
            .remove(manifest::FILE)
            .ok_or_else(|| invalid(manifest::FILE, "required"))?;
        let manifest = String::from_utf8(manifest).map_err(|_| invalid(manifest::FILE, "format"))?;
        let manifest = Manifest::parse(&manifest)?;
        let component = files
            .remove(COMPONENT)
            .ok_or_else(|| invalid(COMPONENT, "required"))?;
        let own = manifest.component();
        let (mut languages, mut icons) = (Texts::new(), BTreeMap::new());
        for (name, content) in &files {
            if let Some(language) = name
                .strip_prefix("strings/")
                .and_then(|n| n.strip_suffix(".json"))
            {
                languages.insert(language.to_owned(), texts(name, content, &own)?);
            } else if let Some(icon) = name.strip_prefix("icons/").and_then(|n| n.strip_suffix(".svg")) {
                let read = std::str::from_utf8(content).ok().and_then(Icon::parse);
                icons.insert(icon.to_owned(), read.ok_or_else(|| invalid(name, "icon"))?);
            }
        }
        let named = languages
            .get("en")
            .is_some_and(|texts| texts.contains_key(&format!("{own}.name")));
        if !named {
            return Err(invalid("strings/en.json", "name"));
        }
        Ok(Self {
            manifest,
            component,
            texts: languages,
            icons,
            digest: Sha256::digest(&statement).into(),
            signature,
        })
    }
}

/// Makes a package of some files, signed when there is a key. What it makes is read back before it is given, so nobody
/// publishes what a campus will refuse.
///
/// # Errors
///
/// As [`Package::read`], and `internal` when the archive cannot be written.
pub fn pack(files: &BTreeMap<String, Vec<u8>>, key: Option<&PublisherKey>) -> Result<Vec<u8>> {
    let mut files: BTreeMap<String, Vec<u8>> = files.clone();
    files.remove(SIGNATURE);
    if let Some(key) = key {
        let signature = key.sign(&statement(&files));
        files.insert(SIGNATURE.to_owned(), signature.write().into_bytes());
    }
    let unwritten = |_| Error::internal("plugins.package_unwritten");
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    let options = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
    for (name, content) in &files {
        zip.start_file(name.as_str(), options).map_err(unwritten)?;
        zip.write_all(content)
            .map_err(|_| Error::internal("plugins.package_unwritten"))?;
    }
    let archive = zip.finish().map_err(unwritten)?.into_inner();
    Package::read(&archive)?;
    Ok(archive)
}
