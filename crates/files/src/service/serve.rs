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
// @package   kampus-files
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! Serving: after the check that the requester may read a file, a link that reads it for a few minutes.
//! When the store signs links at its public address and the content cannot run, the store signs it and
//! answers with the type, disposition and caching the API would set; otherwise the API serves it behind a
//! signature of the file and the moment the link stops working, with the headers that keep content from
//! running, which a store cannot set.

use std::ops::Range;

use bytes::Bytes;
use futures_util::stream::{self, BoxStream, StreamExt};
use kampus_access::Actor;
use kampus_common::{Error, FieldError, Result, Timestamp};
use kampus_module::ServiceContext;
use kampus_storage::{ReadHeaders, StorageKey};
use sqlx::Row;

use crate::service::{COLUMNS, file};
use crate::support::{headers, sign, sniff};
use crate::{File, FileId, Files, LINK_LIFETIME, LinkedFile, SignedUrl, sql};

/// How many files are linked at once.
pub const MAX_LINKS: usize = 100;

/// How much of some content is read from the store at a time, in bytes: what a reader keeps in memory.
const CHUNK: u64 = 2 * 1024 * 1024;

/// Content behind a link, ready to be read whole or in part.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Content {
    /// The file.
    pub file: File,
    /// The media type of what is read: the file's, or that of the conversion.
    pub media_type: String,
    /// Its size in bytes.
    pub size: u64,
    /// Where the store keeps it.
    key: StorageKey,
}

/// What a link is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Use {
    /// Reading it where the browser can show it.
    Read,
    /// Saving it, whatever it is.
    Save,
}

/// What a link reads: the original, or a conversion of it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part<'a> {
    /// The file as uploaded.
    Original,
    /// A conversion of it, such as `thumbnail`.
    Conversion(&'a str),
}

impl Part<'_> {
    /// The name the signature binds; empty for the original.
    const fn name(&self) -> &str {
        match self {
            Self::Original => "",
            Self::Conversion(kind) => kind,
        }
    }
}

impl Files {
    /// A link that reads a file for a few minutes, for an actor who may read it.
    ///
    /// # Errors
    ///
    /// `not_found` for an unknown file or one the actor may not read, `unavailable` when storage fails.
    pub async fn signed_url(
        &self,
        actor: &Actor,
        id: FileId,
        services: &ServiceContext,
    ) -> Result<SignedUrl> {
        let found = self.file(actor, id, services).await?;
        self.link(&found, Part::Original, Use::Read).await
    }

    /// A link as [`Files::signed_url`] gives, that always saves the file, also what a browser would show.
    ///
    /// # Errors
    ///
    /// Those of [`Files::signed_url`].
    pub async fn download_url(
        &self,
        actor: &Actor,
        id: FileId,
        services: &ServiceContext,
    ) -> Result<SignedUrl> {
        let found = self.file(actor, id, services).await?;
        self.link(&found, Part::Original, Use::Save).await
    }

    /// Links to several files at once, such as the pictures of a text, each as [`Files::signed_url`] gives it. Those
    /// the actor may not read, or that are not there, are left out: a text goes on without them.
    ///
    /// # Errors
    ///
    /// `validation` (`files.too_many`) for more than [`MAX_LINKS`], `unavailable` when storage fails.
    pub async fn signed_urls(
        &self,
        actor: &Actor,
        ids: &[FileId],
        services: &ServiceContext,
    ) -> Result<Vec<LinkedFile>> {
        if ids.len() > MAX_LINKS {
            let fields = vec![FieldError::new("files", "max")];
            return Err(Error::validation("files.too_many", fields).with_param("max", MAX_LINKS.to_string()));
        }
        let ids: Vec<uuid::Uuid> = ids.iter().map(FileId::as_uuid).collect();
        let found = {
            let mut conn = self.db.pool().acquire().await.map_err(kampus_db::classify)?;
            self.stored_among_in(&mut conn, &ids).await?
        };
        let mut links = Vec::with_capacity(found.len());
        for file in found {
            if self.readable(actor, &file, services).await? {
                links.push(LinkedFile {
                    link: self.link(&file, Part::Original, Use::Read).await?,
                    file: file.id,
                    name: file.name,
                    media_type: file.media_type,
                    size: file.size,
                });
            }
        }
        Ok(links)
    }

    /// A link to a part of a file, signed for a few minutes: by the store when it signs links and the
    /// content cannot run, by the API otherwise.
    ///
    /// # Errors
    ///
    /// `not_found` for a conversion that is gone, `unavailable` when the database or storage fails.
    pub(crate) async fn link(&self, found: &File, part: Part<'_>, to: Use) -> Result<SignedUrl> {
        let expires = time::OffsetDateTime::now_utc() + LINK_LIFETIME;
        let expires_at = Timestamp::from_offset_date_time(expires);
        if let Some(url) = self.store_link(found, part, to).await? {
            return Ok(SignedUrl { url, expires_at });
        }
        Ok(SignedUrl {
            url: self.api_link(found.id, part, to, expires.unix_timestamp()),
            expires_at,
        })
    }

    /// A link that reads a file for a few minutes, for a module that already decided who may have it. It is one of the
    /// API whatever the store does, so making many asks nothing of the database.
    #[must_use]
    pub fn own_link(&self, id: FileId) -> String {
        let expires = time::OffsetDateTime::now_utc() + LINK_LIFETIME;
        self.api_link(id, Part::Original, Use::Read, expires.unix_timestamp())
    }

    /// A link of the API to a part of a file, signed until an instant.
    fn api_link(&self, id: FileId, part: Part<'_>, to: Use, until: i64) -> String {
        let signature = sign::signature(&self.signing_key, id.as_uuid(), part.name(), until);
        let kind = match part {
            Part::Original => String::new(),
            Part::Conversion(kind) => format!("&kind={kind}"),
        };
        let saved = if to == Use::Save { "&download=true" } else { "" };
        format!(
            "{}/{}/content/{id}?expires={until}&signature={signature}{kind}{saved}",
            self.api_url.trim_end_matches('/'),
            crate::module::NAME,
        )
    }

    /// A link the store signs to a part of a file, answered with the headers the API would set, when the
    /// store signs links and the content cannot run without the headers only the API sets.
    async fn store_link(&self, found: &File, part: Part<'_>, to: Use) -> Result<Option<String>> {
        let Some(storage) = self.storage.as_ref().filter(|s| s.capabilities().presign_read) else {
            return Ok(None);
        };
        let (key, media_type) = match part {
            Part::Original => (self.key_of(found.id).await?, found.media_type.clone()),
            Part::Conversion(kind) => {
                let (key, media_type, _) = self.converted(found.id, kind).await?;
                (key, media_type)
            }
        };
        if !sniff::inert(&media_type) {
            return Ok(None);
        }
        let read = ReadHeaders {
            content_disposition: Some(match to {
                Use::Read => headers::disposition(&found.name, &media_type),
                Use::Save => headers::attachment(&found.name),
            }),
            content_type: Some(media_type),
            cache_control: Some(headers::CACHE_CONTROL.to_owned()),
        };
        storage
            .presign_read(&key, LINK_LIFETIME.unsigned_abs(), &read)
            .await
    }

    /// The content behind a link that is valid and has not expired: that of the file, or of the conversion the link
    /// names, to read with [`Files::read`].
    ///
    /// # Errors
    ///
    /// `not_found` (`files.link_invalid`) for a link that was changed or expired, or a file or conversion
    /// that is gone.
    pub async fn content(
        &self,
        id: FileId,
        part: Part<'_>,
        expires: i64,
        signature: &str,
    ) -> Result<Content> {
        let now = time::OffsetDateTime::now_utc().unix_timestamp();
        if expires < now || !sign::verify(&self.signing_key, id.as_uuid(), part.name(), expires, signature) {
            return Err(Error::not_found("files.link_invalid"));
        }
        let invalid = |_| Error::not_found("files.link_invalid");
        let found = self.stored(id).await.map_err(invalid)?;
        let (key, media_type, size) = match part {
            Part::Original => (self.key_of(id).await?, found.media_type.clone(), found.size),
            Part::Conversion(kind) => self.converted(id, kind).await.map_err(invalid)?,
        };
        Ok(Content {
            file: found,
            media_type,
            size: u64::try_from(size).unwrap_or(0),
            key,
        })
    }

    /// Some bytes of content behind a link, read from the store as the reader takes them, a chunk at a time. The
    /// first chunk is read before it answers, so a store that fails is told and not a stream that breaks.
    ///
    /// # Errors
    ///
    /// `unavailable` when storage fails; one that fails later ends the stream with its error.
    pub async fn read(
        &self,
        content: &Content,
        range: Range<u64>,
    ) -> Result<BoxStream<'static, Result<Bytes>>> {
        let storage = self.storage()?.clone();
        let key = content.key.clone();
        let next = move |at: u64| {
            let (storage, key) = (storage.clone(), key.clone());
            let end = range.end.min(at.saturating_add(CHUNK));
            async move {
                if at >= end {
                    return Ok(None);
                }
                let chunk = storage.get_range(&key, at..end).await?;
                if chunk.is_empty() {
                    return Err(
                        Error::unavailable("files.content_truncated").with_param("key", key.to_string())
                    );
                }
                let after = at.saturating_add(u64::try_from(chunk.len()).unwrap_or(u64::MAX));
                Ok(Some((chunk, after)))
            }
        };
        let Some((first, after)) = next(range.start).await? else {
            return Ok(stream::empty().boxed());
        };
        Ok(stream::iter([Ok(first)])
            .chain(stream::try_unfold(after, next))
            .boxed())
    }

    /// A file with its content, whoever asks: for a module that already decided who may have it, such as the logo
    /// a mail carries.
    ///
    /// # Errors
    ///
    /// `not_found` for an unknown file, `unavailable` when storage fails.
    pub async fn content_for_module(&self, id: FileId) -> Result<(File, Bytes)> {
        let found = self.stored(id).await?;
        let data = self.storage()?.get(&self.key_of(id).await?).await?;
        Ok((found, data))
    }

    /// The content of some files, to read with [`Files::read`], whoever asks: for a module that already decided who may
    /// have them. One that is gone is left out.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn contents_among(&self, ids: &[FileId]) -> Result<Vec<Content>> {
        let rows = sqlx::query(sql(format!(
            "select {COLUMNS}, b.storage_key from {} f join {} b on b.id = f.blob_id where f.id = any($1) order by f.id",
            self.table("file"),
            self.table("blob")
        )))
        .bind(ids.iter().map(FileId::as_uuid).collect::<Vec<_>>())
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        rows.iter()
            .map(|row| {
                let found = file(row);
                Ok(Content {
                    media_type: found.media_type.clone(),
                    size: u64::try_from(found.size).unwrap_or(0),
                    key: StorageKey::new(row.get::<String, _>("storage_key"))?,
                    file: found,
                })
            })
            .collect()
    }

    /// The storage key of the content of a file.
    pub(super) async fn key_of(&self, id: FileId) -> Result<StorageKey> {
        let key: String = sqlx::query_scalar(sql(format!(
            "select b.storage_key from {} f join {} b on b.id = f.blob_id where f.id = $1",
            self.table("file"),
            self.table("blob")
        )))
        .bind(id.as_uuid())
        .fetch_optional(self.db.pool())
        .await
        .map_err(kampus_db::classify)?
        .ok_or_else(|| Error::not_found("files.file_not_found"))?;
        StorageKey::new(key)
    }

    /// The storage key, the media type and the size of a finished conversion of a file.
    async fn converted(&self, id: FileId, kind: &str) -> Result<(StorageKey, String, i64)> {
        let row = sqlx::query(sql(format!(
            "select r.storage_key, r.media_type, r.size from {} f join {} c on c.source_blob_id = f.blob_id
             join {} r on r.id = c.result_blob_id where f.id = $1 and c.kind = $2 and c.state = 'done'",
            self.table("file"),
            self.table("conversion"),
            self.table("blob")
        )))
        .bind(id.as_uuid())
        .bind(kind)
        .fetch_optional(self.db.pool())
        .await
        .map_err(kampus_db::classify)?
        .ok_or_else(|| Error::not_found("files.conversion_not_found"))?;
        Ok((
            StorageKey::new(row.get::<String, _>("storage_key"))?,
            row.get("media_type"),
            row.get("size"),
        ))
    }
}
