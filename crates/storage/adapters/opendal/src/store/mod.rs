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
// @package   kampus-storage-opendal
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The store on OpenDAL: its configuration, its operations and how its errors map to the port.

use std::ops::Range;
use std::path::Path;
use std::time::{Duration, SystemTime};

use async_trait::async_trait;
use bytes::Bytes;
use kampus_common::{Error, Result};
use kampus_storage::{Capabilities, Listed, ObjectInfo, ReadHeaders, Storage, StorageKey, verify};
use opendal::layers::{RetryLayer, TimeoutLayer};
use opendal::{ErrorKind as DalKind, Operator, services};

/// How long a store on the network may take to answer about a blob: whether it exists, or that it is gone.
const ANSWER_TIMEOUT: Duration = Duration::from_secs(10);

/// How long one transfer to or from a store on the network may take, the largest file on a slow network included.
const TRANSFER_TIMEOUT: Duration = Duration::from_secs(120);

/// How many times an operation that failed for a passing reason is tried again.
const RETRIES: usize = 2;

/// Where the store on the local disk writes a blob until it is complete.
const WRITING: &str = ".incoming";

/// How long content being written may go without changing before it counts as left behind.
const LEFT_BEHIND: Duration = Duration::from_hours(24);

/// The settings of an S3-compatible store.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct S3Config {
    /// The endpoint, for stores other than AWS (`http://seaweedfs:8333`); `None` for AWS.
    pub endpoint: Option<String>,
    /// The region (`us-east-1` for most S3-compatible stores).
    pub region: String,
    /// The bucket.
    pub bucket: String,
    /// A prefix inside the bucket, so several installations can share it.
    pub root: String,
    /// The access key.
    pub access_key_id: String,
    /// The secret key.
    pub secret_access_key: String,
    /// The address browsers reach the store at (`https://files.example.org`), which signed links point
    /// to; without it the store signs no links.
    pub public_url: Option<String>,
}

/// Deletes the content a process that stopped halfway left in the directory of what is being written. What another
/// process writes now is recent and stays; what cannot be looked at or deleted waits for the next time.
fn clear_left_behind(writing: &Path) {
    let Ok(entries) = std::fs::read_dir(writing) else {
        return;
    };
    for entry in entries.flatten() {
        let left = entry.metadata().is_ok_and(|of| {
            of.is_file()
                && of
                    .modified()
                    .is_ok_and(|at| at.elapsed().is_ok_and(|since| since > LEFT_BEHIND))
        });
        if left {
            drop(std::fs::remove_file(entry.path()));
        }
    }
}

/// A file store on OpenDAL.
#[derive(Debug, Clone)]
pub struct OpendalStorage {
    /// The OpenDAL operator of the backend.
    operator: Operator,
    /// The same backend at the address browsers reach, which only signs links.
    public: Option<Operator>,
}

impl OpendalStorage {
    /// A store on the local disk under `root`; blobs are written to a temporary directory and moved into
    /// place once complete. What was left halfway there for more than a day is deleted.
    ///
    /// # Errors
    ///
    /// An `unavailable` error when the backend cannot be configured.
    pub fn local(root: &str) -> Result<Self> {
        opendal::install_default();
        let writing = format!("{}/{WRITING}", root.trim_end_matches('/'));
        clear_left_behind(Path::new(&writing));
        let builder = services::Fs::default().root(root).atomic_write_dir(&writing);
        Ok(Self {
            operator: Operator::new(builder).map_err(unavailable)?,
            public: None,
        })
    }

    /// A store in an S3-compatible bucket, which signs links at its public address when it has one. An operation that
    /// takes too long fails, so a store that stops answering never holds the requests that wait for it, and one that
    /// fails for a passing reason is tried again.
    ///
    /// # Errors
    ///
    /// An `unavailable` error when the backend cannot be configured.
    pub fn s3(config: &S3Config) -> Result<Self> {
        opendal::install_default();
        let at = |endpoint: Option<&str>| {
            let mut builder = services::S3::default()
                .bucket(&config.bucket)
                .region(&config.region)
                .root(&config.root)
                .access_key_id(&config.access_key_id)
                .secret_access_key(&config.secret_access_key);
            if let Some(endpoint) = endpoint {
                builder = builder.endpoint(endpoint);
            }
            Operator::new(builder)
                .map(|operator| {
                    operator
                        .layer(
                            TimeoutLayer::new()
                                .with_timeout(ANSWER_TIMEOUT)
                                .with_io_timeout(TRANSFER_TIMEOUT),
                        )
                        .layer(RetryLayer::new().with_max_times(RETRIES))
                })
                .map_err(unavailable)
        };
        Ok(Self {
            operator: at(config.endpoint.as_deref())?,
            public: config
                .public_url
                .as_deref()
                .map(|url| at(Some(url)))
                .transpose()?,
        })
    }
}

#[async_trait]
impl Storage for OpendalStorage {
    fn capabilities(&self) -> Capabilities {
        Capabilities {
            presign_read: self
                .public
                .as_ref()
                .is_some_and(|public| public.info().capability().presign_read),
        }
    }

    async fn put(&self, key: &StorageKey, data: Bytes, sha256: [u8; 32]) -> Result<()> {
        verify(key, &data, &sha256)?;
        self.operator
            .write(key.as_str(), data)
            .await
            .map(drop)
            .map_err(unavailable)
    }

    async fn get(&self, key: &StorageKey) -> Result<Bytes> {
        self.operator
            .read(key.as_str())
            .await
            .map(|buffer| buffer.to_bytes())
            .map_err(|error| failure(key, error))
    }

    async fn get_range(&self, key: &StorageKey, range: Range<u64>) -> Result<Bytes> {
        self.operator
            .read_with(key.as_str())
            .range(range)
            .await
            .map(|buffer| buffer.to_bytes())
            .map_err(|error| failure(key, error))
    }

    async fn head(&self, key: &StorageKey) -> Result<Option<ObjectInfo>> {
        match self.operator.stat(key.as_str()).await {
            Ok(meta) => Ok(Some(ObjectInfo {
                size: meta.content_length(),
            })),
            Err(error) if error.kind() == DalKind::NotFound => Ok(None),
            Err(error) => Err(unavailable(error)),
        }
    }

    async fn list(&self, under: &StorageKey) -> Result<Vec<Listed>> {
        let entries = self
            .operator
            .list_with(&format!("{under}/"))
            .recursive(true)
            .await
            .map_err(unavailable)?;
        Ok(entries
            .iter()
            .filter(|entry| entry.metadata().is_file())
            .filter_map(|entry| {
                Some(Listed {
                    key: StorageKey::new(entry.path()).ok()?,
                    size: entry.metadata().content_length(),
                    modified: entry.metadata().last_modified().map(SystemTime::from),
                })
            })
            .collect())
    }

    async fn delete(&self, key: &StorageKey) -> Result<()> {
        self.operator.delete(key.as_str()).await.map_err(unavailable)
    }

    async fn copy(&self, from: &StorageKey, to: &StorageKey) -> Result<()> {
        if self.operator.info().capability().copy {
            return self
                .operator
                .copy(from.as_str(), to.as_str())
                .await
                .map(drop)
                .map_err(|error| failure(from, error));
        }
        let data = self.get(from).await?;
        self.operator
            .write(to.as_str(), data)
            .await
            .map(drop)
            .map_err(unavailable)
    }

    async fn presign_read(
        &self,
        key: &StorageKey,
        ttl: Duration,
        headers: &ReadHeaders,
    ) -> Result<Option<String>> {
        let Some(public) = self.public.as_ref().filter(|_| self.capabilities().presign_read) else {
            return Ok(None);
        };
        let mut request = public.presign_read_with(key.as_str(), ttl);
        if let Some(value) = &headers.content_type {
            request = request.override_content_type(value);
        }
        if let Some(value) = &headers.content_disposition {
            request = request.override_content_disposition(value);
        }
        if let Some(value) = &headers.cache_control {
            request = request.override_cache_control(value);
        }
        let signed = request.await.map_err(unavailable)?;
        Ok(Some(signed.uri().to_string()))
    }

    async fn check(&self) -> Result<()> {
        self.operator.check().await.map_err(unavailable)
    }
}

/// Maps a backend failure about a blob: missing blobs are `not_found`, everything else `unavailable`.
fn failure(key: &StorageKey, error: opendal::Error) -> Error {
    if error.kind() == DalKind::NotFound {
        Error::not_found("storage.not_found").with_param("key", key.as_str())
    } else {
        unavailable(error)
    }
}

/// Wraps a backend failure as `unavailable`.
fn unavailable(error: opendal::Error) -> Error {
    Error::unavailable("storage.unavailable").with_source(error)
}
