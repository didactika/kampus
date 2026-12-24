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
// @package   kampus-activity-folder
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! A folder in one file: a ZIP written while it is sent, so its size is never in memory nor on a disk.

use std::io::{self, Write};
use std::sync::{Arc, Mutex, PoisonError};

use bytes::Bytes;
use futures_util::StreamExt;
use futures_util::stream::{self, BoxStream};
use kampus_access::Actor;
use kampus_activities::ModuleId;
use kampus_common::{Error, Result, Timestamp};
use kampus_files::{Content, Files};
use kampus_module::ServiceContext;
use tokio::sync::mpsc;
use zip::write::{SimpleFileOptions, StreamWriter};
use zip::{CompressionMethod, ZipWriter};

use super::path::{name_of, within};
use super::{Folders, NAME};
use crate::{Archive, Entry};

/// A folder being sent whole.
pub struct Download {
    /// The name of the file.
    pub name: String,
    /// Its content, made as it is read.
    pub content: BoxStream<'static, Result<Bytes>>,
}

impl std::fmt::Debug for Download {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Download")
            .field("name", &self.name)
            .finish_non_exhaustive()
    }
}

/// What was written of the archive and not sent yet.
#[derive(Debug, Clone, Default)]
struct Written(Arc<Mutex<Vec<u8>>>);

impl Written {
    /// Takes what there is.
    fn take(&self) -> Bytes {
        std::mem::take(&mut *self.0.lock().unwrap_or_else(PoisonError::into_inner)).into()
    }
}

impl Write for Written {
    fn write(&mut self, data: &[u8]) -> io::Result<usize> {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .extend_from_slice(data);
        Ok(data.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// The archive being written.
type Zip = Box<ZipWriter<StreamWriter<Written>>>;

/// Whether content of a type is worth compressing: what is already compressed only takes time.
fn compresses(media_type: &str) -> bool {
    media_type.starts_with("text/")
        || ["json", "xml", "javascript", "svg"]
            .iter()
            .any(|kind| media_type.contains(kind) && !media_type.contains("openxml"))
}

/// How an entry is written, with the moment it was added.
fn options(added: Timestamp, content: Option<&Content>) -> SimpleFileOptions {
    let at = added.as_offset_date_time();
    let moment = zip::DateTime::from_date_and_time(
        u16::try_from(at.year()).unwrap_or(1980),
        at.month().into(),
        at.day(),
        at.hour(),
        at.minute(),
        at.second(),
    );
    let level = i64::from(content.is_some_and(|c| compresses(&c.media_type)));
    SimpleFileOptions::default()
        .compression_method(CompressionMethod::Deflated)
        .compression_level(Some(level))
        .large_file(content.is_some_and(|c| c.size >= u64::from(u32::MAX)))
        .last_modified_time(moment.unwrap_or_default())
}

/// A failure of the writer of the archive.
fn broken(source: impl std::error::Error + Send + Sync + 'static) -> Error {
    Error::internal("activity_folder.archive").with_source(source)
}

/// Does something away from the requests, as compressing takes the processor.
async fn away<T: Send + 'static>(work: impl FnOnce() -> Result<T> + Send + 'static) -> Result<T> {
    tokio::task::spawn_blocking(work).await.map_err(broken)?
}

/// Does a step of the archive.
async fn step(mut zip: Zip, work: impl FnOnce(&mut Zip) -> Result<()> + Send + 'static) -> Result<Zip> {
    away(move || work(&mut zip).map(|()| zip)).await
}

/// Writes the archive and sends it as it goes; it ends when whoever reads it leaves.
async fn write(
    files: Files,
    inside: Vec<(String, Timestamp, Option<Content>)>,
    to: &mpsc::Sender<Result<Bytes>>,
) -> Result<()> {
    let written = Written::default();
    let mut zip = Box::new(ZipWriter::new_stream(written.clone()));
    for (path, added, content) in inside {
        let options = options(added, content.as_ref());
        let Some(content) = content else {
            zip = step(zip, move |zip| zip.add_directory(path, options).map_err(broken)).await?;
            continue;
        };
        zip = step(zip, move |zip| zip.start_file(path, options).map_err(broken)).await?;
        let mut data = files.read(&content, 0..content.size).await?;
        while let Some(chunk) = data.next().await {
            let chunk = chunk?;
            zip = step(zip, move |zip| zip.write_all(&chunk).map_err(broken)).await?;
            if to.send(Ok(written.take())).await.is_err() {
                return Ok(());
            }
        }
    }
    away(move || zip.finish().map(drop).map_err(broken)).await?;
    let _ = to.send(Ok(written.take())).await;
    Ok(())
}

impl Folders {
    /// A folder whole in one file, for whoever may open it.
    ///
    /// # Errors
    ///
    /// Those of opening the folder, and `conflict` when it is not offered: `activity_folder.archive_off`, or
    /// `activity_folder.archive_too_large`.
    pub async fn archive(&self, actor: &Actor, id: ModuleId, services: &ServiceContext) -> Result<Download> {
        let module = self.activities.opened(actor, id, NAME, services).await?.module;
        let folder = self.found(actor, &module).await?;
        match folder.archive {
            Archive::Offered => {}
            Archive::Off => return Err(Error::conflict("activity_folder.archive_off")),
            Archive::TooLarge => return Err(Error::conflict("activity_folder.archive_too_large")),
        }
        let name = name_of(&module.title);
        let ids: Vec<_> = folder.entries.iter().filter_map(|e| e.file).collect();
        let mut contents: std::collections::HashMap<_, _> = self
            .files
            .contents_among(&ids)
            .await?
            .into_iter()
            .map(|c| (c.file.id, c))
            .collect();
        let inside = folder
            .entries
            .into_iter()
            .filter_map(
                |Entry {
                     path,
                     file,
                     created_at,
                     ..
                 }| {
                    let content = match file {
                        Some(file) => Some(contents.remove(&file)?),
                        None => None,
                    };
                    Some((within(&name, &path), created_at, content))
                },
            )
            .collect();
        let (to, from) = mpsc::channel(1);
        let files = self.files.clone();
        tokio::spawn(async move {
            if let Err(failure) = write(files, inside, &to).await {
                let _ = to.send(Err(failure)).await;
            }
        });
        Ok(Download {
            name: format!("{name}.zip"),
            content: stream::unfold(from, |mut from| async move {
                from.recv().await.map(|part| (part, from))
            })
            .boxed(),
        })
    }
}
