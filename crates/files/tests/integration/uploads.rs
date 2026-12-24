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

//! Uploads whose content arrives little by little: a connection that fails, the sender that goes on where the upload
//! is, what a person may have waiting, and what each file is to whoever sent it.

use bytes::Bytes;
use futures_util::stream::{self, Stream};
use kampus_common::{Error, ErrorKind, Result};
use kampus_files::service::receive::Sent;
use kampus_files::{Upload, UploadId};

use crate::world::{World, world};

/// Content that arrives in pieces, and then the connection fails or not.
fn arriving(
    pieces: &[&'static [u8]],
    fails: bool,
) -> impl Stream<Item = Result<Bytes>> + Send + Unpin + use<> {
    let mut items: Vec<Result<Bytes>> = pieces.iter().map(|p| Ok(Bytes::from_static(p))).collect();
    if fails {
        items.push(Err(Error::unavailable("testing.connection")));
    }
    stream::iter(items)
}

impl World {
    /// Opens an upload of Ana's into an area.
    async fn open(&self, area: &str, size: i64) -> Upload {
        self.files
            .open_upload(
                &self.ana,
                (area, self.campus),
                "notes.txt",
                size,
                Some("text/plain"),
            )
            .await
            .unwrap()
    }

    /// How many blobs the store holds under a place.
    async fn stored_under(&self, place: &str) -> usize {
        let place = kampus_storage::StorageKey::new(place).unwrap();
        self.storage.list(&place).await.unwrap().len()
    }
}

#[tokio::test]
async fn a_sender_whose_connection_failed_goes_on_where_the_upload_is() {
    let w = world().await;
    let f = &w.files;
    let upload = w.open("testing.docs", 12).await;
    let broken = f
        .receive_upload(
            &w.ana,
            upload.id,
            Sent::Whole(Some(12)),
            arriving(&[b"the ", b"note"], true),
        )
        .await
        .unwrap_err();
    assert_eq!(broken.code(), "files.upload_interrupted");
    let so_far = f.upload(&w.ana, upload.id).await.unwrap();
    assert_eq!((so_far.received, so_far.received_bytes), (false, 8));
    let hidden = f.upload(&w.bea, upload.id).await.unwrap_err();
    assert_eq!(hidden.kind(), ErrorKind::NotFound);
    let early = f.complete_upload(&w.ana, upload.id).await.unwrap_err();
    assert_eq!(early.code(), "files.upload_empty");
    let again = Sent::Range {
        start: 4,
        end: 12,
        total: 12,
    };
    let elsewhere = f
        .receive_upload(&w.ana, upload.id, again, arriving(&[b"notes..."], false))
        .await
        .unwrap_err();
    assert_eq!(elsewhere.code(), "files.upload_offset");
    assert_eq!(
        elsewhere.params(),
        [("received_bytes".to_owned(), "8".to_owned())]
    );
    let some = Sent::Range {
        start: 8,
        end: 10,
        total: 12,
    };
    let some = f
        .receive_upload(&w.ana, upload.id, some, arriving(&[b"s "], false))
        .await
        .unwrap();
    assert_eq!((some.received, some.received_bytes), (false, 10));
    let rest = Sent::Range {
        start: 10,
        end: 12,
        total: 12,
    };
    let whole = f
        .receive_upload(&w.ana, upload.id, rest, arriving(&[b"of"], false))
        .await
        .unwrap();
    assert_eq!((whole.received, whole.received_bytes), (true, 12));
    let file = f.complete_upload(&w.ana, upload.id).await.unwrap();
    assert_eq!(&f.read_content(file.id).await.unwrap()[..], b"the notes of");
    assert_eq!(w.stored_under("incoming").await, 0, "the parts are gone");
    w.drop().await;
}

#[tokio::test]
async fn content_larger_than_a_part_arrives_whole_and_a_sender_that_leaves_before_the_answer_completes_it() {
    let w = world().await;
    let f = &w.files;
    let piece: &'static [u8] = Box::leak(vec![b'k'; 3 * 1024 * 1024].into_boxed_slice());
    let size = 3 * 3 * 1024 * 1024;
    let upload = w.open("testing.large", size).await;
    let received = f
        .receive_upload(&w.ana, upload.id, Sent::Whole(None), arriving(&[piece; 3], false))
        .await
        .unwrap();
    assert_eq!((received.received, received.received_bytes), (true, size));
    let file = f.complete_upload(&w.ana, upload.id).await.unwrap();
    assert_eq!((file.size, file.media_type.as_str()), (size, "text/plain"));

    let left = w.open("testing.docs", 9).await;
    f.receive_upload(&w.ana, left.id, Sent::Whole(Some(9)), arriving(&[b"half "], true))
        .await
        .unwrap_err();
    let end = Sent::Range {
        start: 5,
        end: 9,
        total: 9,
    };
    f.receive_upload(&w.ana, left.id, end, arriving(&[b"way", b"."], true))
        .await
        .unwrap_err();
    let all = f.upload(&w.ana, left.id).await.unwrap();
    assert_eq!((all.received, all.received_bytes), (false, 9));
    let file = f.complete_upload(&w.ana, left.id).await.unwrap();
    assert_eq!(&f.read_content(file.id).await.unwrap()[..], b"half way.");
    w.drop().await;
}

#[tokio::test]
async fn an_upload_never_takes_more_than_it_was_opened_for_nor_keeps_what_is_refused() {
    let w = world().await;
    let f = &w.files;
    let upload = w.open("testing.docs", 8).await;
    let told = f
        .receive_upload(&w.ana, upload.id, Sent::Whole(Some(9)), arriving(&[], false))
        .await
        .unwrap_err();
    assert_eq!(told.code(), "files.too_large");
    let untold = f
        .receive_upload(
            &w.ana,
            upload.id,
            Sent::Whole(None),
            arriving(&[b"four", b"more."], false),
        )
        .await
        .unwrap_err();
    assert_eq!(untold.code(), "files.too_large");
    f.receive_upload(&w.ana, upload.id, Sent::Whole(None), arriving(&[b"%PDF"], true))
        .await
        .unwrap_err();
    let rest = Sent::Range {
        start: 4,
        end: 8,
        total: 8,
    };
    let refused = f
        .receive_upload(&w.ana, upload.id, rest, arriving(&[b"-1.7"], false))
        .await
        .unwrap_err();
    assert_eq!(refused.code(), "files.type_not_allowed");
    assert_eq!(f.upload(&w.ana, upload.id).await.unwrap().received_bytes, 0);
    assert_eq!(w.stored_under("incoming").await, 0);
    w.drop().await;
}

#[tokio::test]
async fn the_parts_of_an_upload_that_expired_go_with_the_purge() {
    let w = world().await;
    let f = &w.files;
    let upload = w.open("testing.docs", 8).await;
    f.receive_upload(
        &w.ana,
        upload.id,
        Sent::Whole(Some(8)),
        arriving(&[b"four"], true),
    )
    .await
    .unwrap_err();
    assert_eq!(w.stored_under("incoming").await, 1);
    w.run("update {s}.upload set expires_at = now() - interval '1 minute'")
        .await;
    assert_eq!(f.purge().await.unwrap().uploads, 1);
    assert_eq!(w.stored_under("incoming").await, 0);
    w.drop().await;
}

#[tokio::test]
async fn a_person_has_only_so_much_waiting_until_it_is_attached_or_a_day_passes() {
    let w = world().await;
    let f = &w.files;
    let gigabyte = 1024 * 1024 * 1024;
    let opened =
        async |area: &str, size: i64| f.open_upload(&w.ana, (area, w.campus), "a.txt", size, None).await;
    opened("testing.large", gigabyte).await.unwrap();
    opened("testing.large", gigabyte).await.unwrap();
    let full = opened("testing.docs", 1).await.unwrap_err();
    assert_eq!(full.code(), "files.too_many_pending");
    w.run("update {s}.upload set expires_at = now() - interval '1 minute'")
        .await;
    let sent = opened("testing.docs", 5).await.unwrap();
    f.send_upload(&w.ana, sent.id, Bytes::from_static(b"hello"))
        .await
        .unwrap();
    w.run(
        "update {s}.upload set stored_bytes = 2::bigint * 1024 * 1024 * 1024 where blob_id is not null;
           update {s}.upload set expires_at = now() - interval '1 minute'",
    )
    .await;
    let stored = opened("testing.docs", 1).await.unwrap_err();
    assert_eq!(
        stored.code(),
        "files.too_many_pending",
        "what was stored counts after it expires"
    );
    f.purge().await.unwrap();
    assert_eq!(
        opened("testing.docs", 1).await.unwrap_err().code(),
        "files.too_many_pending"
    );
    w.run("update {s}.upload set expires_at = now() + interval '1 hour'")
        .await;
    let file = f.complete_upload(&w.ana, sent.id).await.unwrap();
    assert_eq!(
        opened("testing.docs", 1).await.unwrap_err().code(),
        "files.too_many_pending"
    );
    w.attach(&file).await.unwrap();
    for _ in 0..200 {
        opened("testing.docs", 1).await.unwrap();
    }
    assert_eq!(
        opened("testing.docs", 1).await.unwrap_err().code(),
        "files.too_many_pending"
    );
    w.run("update {s}.upload set created_at = now() - interval '25 hours'")
        .await;
    opened("testing.docs", 1).await.unwrap();
    w.drop().await;
}

#[tokio::test]
async fn a_campus_sets_how_much_a_person_has_waiting() {
    let w = world().await;
    let f = &w.files;
    let opened = async |size: i64| {
        f.open_upload(&w.ana, ("testing.docs", w.campus), "a.txt", size, None)
            .await
    };
    w.set("files.pending_files", w.campus, 2).await;
    opened(1).await.unwrap();
    opened(1).await.unwrap();
    let full = opened(1).await.unwrap_err();
    assert_eq!(full.code(), "files.too_many_pending");
    w.set("files.pending_files", w.campus, 100).await;
    w.set("files.pending_megabytes", w.campus, 1).await;
    w.run("update {s}.upload set max_size = 1024 * 1024 - 11").await;
    w.run("delete from {s}.upload where id <> (select id from {s}.upload limit 1)")
        .await;
    let sent = opened(10).await.unwrap();
    assert_eq!(opened(10).await.unwrap_err().code(), "files.too_many_pending");
    let deliver = async || {
        f.send_upload(&w.ana, sent.id, Bytes::from_static(b"0123456789"))
            .await
    };
    deliver().await.unwrap();
    assert_eq!(
        deliver().await.unwrap_err().code(),
        "files.too_many_pending",
        "content sent again counts besides"
    );
    w.set("files.pending_megabytes", w.campus, 2).await;
    deliver().await.unwrap();
    w.drop().await;
}

#[tokio::test]
async fn the_same_content_is_to_each_file_the_type_it_was_sent_as() {
    let w = world().await;
    let f = &w.files;
    let send = async |name: &'static str, said: &'static str| {
        let upload: UploadId = f
            .open_upload(&w.ana, ("testing.docs", w.campus), name, 8, Some(said))
            .await
            .unwrap()
            .id;
        f.send_upload(&w.ana, upload, Bytes::from_static(b"a,b\n1,2\n"))
            .await
            .unwrap();
        f.complete_upload(&w.ana, upload).await.unwrap()
    };
    let table = send("table.csv", "text/csv").await;
    let notes = send("notes.txt", "text/plain").await;
    assert_eq!(w.count("select count(*) from {s}.blob").await, 1);
    assert_eq!(
        (table.media_type.as_str(), notes.media_type.as_str()),
        ("text/csv", "text/plain")
    );
    w.drop().await;
}

#[tokio::test]
async fn content_no_record_knows_is_found_in_the_store_and_removed() {
    let w = world().await;
    let f = &w.files;
    w.upload("kept.txt", b"kept").await;
    for (content, days) in [
        (&b"left by a process that stopped"[..], 2),
        (b"just stored", 0),
        (b"kept", 9),
    ] {
        let hash = kampus_storage::sha256(content);
        let key = kampus_storage::StorageKey::for_hash(&hash);
        w.storage
            .put(&key, Bytes::from_static(content), hash)
            .await
            .unwrap();
        w.age(&key, days);
    }
    for (name, days) in [
        ("incoming/gone/part", 3),
        ("incoming/open/part", 0),
        ("other/place", 9),
    ] {
        let key = kampus_storage::StorageKey::new(name).unwrap();
        w.storage
            .put(&key, Bytes::from_static(b"part"), kampus_storage::sha256(b"part"))
            .await
            .unwrap();
        w.age(&key, days);
    }
    let swept = f.sweep().await.unwrap();
    assert_eq!((swept.contents, swept.parts), (1, 1));
    assert_eq!(f.sweep().await.unwrap().contents, 0, "found once");
    assert_eq!(
        (w.stored_under("incoming").await, w.stored_under("other").await),
        (1, 1)
    );
    w.run("update {s}.trash set since = now() - interval '8 days'")
        .await;
    assert_eq!(f.purge().await.unwrap().blobs, 1);
    let left =
        kampus_storage::StorageKey::for_hash(&kampus_storage::sha256(b"left by a process that stopped"));
    assert_eq!(w.storage.head(&left).await.unwrap(), None);
    w.drop().await;
}

#[tokio::test]
async fn an_upload_past_its_hour_takes_nothing_and_a_file_has_one_owner() {
    let w = world().await;
    let f = &w.files;
    let late = f
        .open_upload(&w.ana, ("testing.docs", w.campus), "late.txt", 16, None)
        .await
        .unwrap();
    w.run(&format!(
        "update {{s}}.upload set expires_at = now() - interval '1 minute' where id = '{}'",
        late.id
    ))
    .await;
    let refused = f
        .send_upload(&w.ana, late.id, Bytes::from_static(b"too late"))
        .await
        .unwrap_err();
    assert_eq!(refused.code(), "files.upload_expired");
    assert_eq!(
        f.complete_upload(&w.ana, late.id).await.unwrap_err().code(),
        "files.upload_expired"
    );
    let file = w.upload("notes.txt", b"some notes").await;
    w.attach(&file).await.unwrap();
    assert_eq!(
        w.attach(&file).await.unwrap_err().code(),
        "files.already_attached",
        "what one thing owns is not given to another"
    );
    w.drop().await;
}
