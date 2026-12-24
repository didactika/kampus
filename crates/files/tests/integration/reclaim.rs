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
//! What goes when nobody uses it any more: the files of a scope that is deleted, content a scope left behind, and
//! what the purge must leave alone because it came back into use while it ran.

use kampus_access::{PrincipalId, ScopeKind};
use kampus_storage::StorageKey;

use crate::world::{who, world};

#[tokio::test]
async fn deleting_a_scope_releases_the_content_and_the_quotas_of_its_files() {
    let w = world().await;
    let f = &w.files;
    let course = w.course().await;
    let section = w.access.create_scope(course, ScopeKind::Section).await.unwrap();
    w.attached_in(w.campus, "shared.txt", b"shared by both").await;
    w.attached_in(course, "again.txt", b"shared by both").await;
    w.attached_in(section, "only.txt", b"only here").await;
    let mut tx = w.db.begin().await.unwrap();
    assert_eq!(f.detach_within_in(&mut tx, course).await.unwrap(), 2);
    w.access.delete_scope_in(&mut tx, course).await.unwrap();
    tx.commit().await.unwrap();
    let ana = PrincipalId::from_uuid(who(&w.ana).unwrap());
    assert_eq!(f.quota(&w.ana, w.campus).await.unwrap().used_bytes, 14);
    assert_eq!(f.person_quota(&w.ana, ana).await.unwrap().used_bytes, 14);
    assert_eq!(
        w.count("select count(*) from {s}.trash").await,
        1,
        "the content nobody else uses waits to be deleted"
    );
    assert_eq!(w.count("select max(ref_count)::bigint from {s}.blob").await, 1);
    w.drop().await;
}

#[tokio::test]
async fn the_purge_finds_the_content_of_files_that_went_with_their_scope() {
    let w = world().await;
    let course = w.course().await;
    w.attached_in(course, "lost.txt", b"lost").await;
    w.attached_in(w.campus, "kept.txt", b"kept").await;
    let mut tx = w.db.begin().await.unwrap();
    w.access.delete_scope_in(&mut tx, course).await.unwrap();
    tx.commit().await.unwrap();
    assert_eq!(
        w.files.purge().await.unwrap().blobs,
        0,
        "it waits in the trash first"
    );
    w.run("update {s}.trash set since = now() - interval '8 days'")
        .await;
    assert_eq!(w.files.purge().await.unwrap().blobs, 1);
    assert_eq!(w.count("select count(*) from {s}.blob").await, 1);
    w.drop().await;
}

#[tokio::test]
async fn content_found_again_in_the_trash_stays_for_the_upload_that_found_it() {
    let w = world().await;
    let f = &w.files;
    let old = w.upload("old.txt", b"the same words").await;
    let mut tx = w.db.begin().await.unwrap();
    f.detach_in(&mut tx, old.id).await.unwrap();
    tx.commit().await.unwrap();
    w.run("update {s}.trash set since = now() - interval '8 days'")
        .await;
    let upload = f
        .open_upload(&w.ana, ("testing.docs", w.campus), "new.txt", 14, None)
        .await
        .unwrap();
    f.send_upload(&w.ana, upload.id, bytes::Bytes::from_static(b"the same words"))
        .await
        .unwrap();
    assert_eq!(f.purge().await.unwrap().blobs, 0);
    let file = f.complete_upload(&w.ana, upload.id).await.unwrap();
    assert_eq!(&f.read_content(file.id).await.unwrap()[..], b"the same words");
    w.drop().await;
}

#[tokio::test]
async fn content_missing_from_the_store_is_stored_again_when_it_is_uploaded_again() {
    let w = world().await;
    let f = &w.files;
    let old = w.upload("old.txt", b"half deleted").await;
    let mut tx = w.db.begin().await.unwrap();
    f.detach_in(&mut tx, old.id).await.unwrap();
    tx.commit().await.unwrap();
    let key = StorageKey::for_hash(&kampus_storage::sha256(b"half deleted"));
    w.storage.delete(&key).await.unwrap();
    let file = w.upload("new.txt", b"half deleted").await;
    assert_eq!(&f.read_content(file.id).await.unwrap()[..], b"half deleted");
    w.drop().await;
}

#[tokio::test]
async fn an_upload_completed_twice_at_once_makes_one_file() {
    let w = world().await;
    let f = &w.files;
    let upload = f
        .open_upload(&w.ana, ("testing.docs", w.campus), "once.txt", 4, None)
        .await
        .unwrap();
    f.send_upload(&w.ana, upload.id, bytes::Bytes::from_static(b"once"))
        .await
        .unwrap();
    let (one, two) = tokio::join!(
        f.complete_upload(&w.ana, upload.id),
        f.complete_upload(&w.ana, upload.id)
    );
    assert_eq!(u8::from(one.is_ok()) + u8::from(two.is_ok()), 1);
    assert_eq!(w.count("select count(*) from {s}.file").await, 1);
    w.drop().await;
}

#[tokio::test]
async fn a_copy_is_made_on_the_connection_of_the_change_that_asks_for_it() {
    let w = world().await;
    let source = w.attached_in(w.campus, "source.txt", b"source").await;
    let mut held = Vec::new();
    for _ in 0..3 {
        held.push(w.db.pool().acquire().await.unwrap());
    }
    let mut tx = w.db.begin().await.unwrap();
    let copied = tokio::time::timeout(
        std::time::Duration::from_secs(5),
        w.files.copy_attached_in(&mut tx, source.id, w.campus),
    )
    .await
    .expect("it never waits for a second connection")
    .unwrap();
    assert!(copied.attached);
    tx.commit().await.unwrap();
    drop(held);
    w.drop().await;
}

#[tokio::test]
async fn many_files_are_attached_and_copied_together_or_not_at_all() {
    let w = world().await;
    let mut ids = Vec::new();
    for (name, content) in [("a.txt", b"one"), ("b.txt", b"two"), ("c.txt", b"six")] {
        ids.push(w.upload(name, content).await.id);
    }
    let unknown = kampus_files::FileId::generate();
    let used = w.files.quota(&w.ana, w.campus).await.unwrap().used_bytes;
    let mut tx = w.db.begin().await.unwrap();
    let some = [ids[0], unknown];
    let refused = w
        .files
        .attach_among_in(&mut tx, &some, "testing.docs", None)
        .await
        .unwrap_err();
    assert_eq!(refused.code(), "files.file_not_found");
    let refused = w
        .files
        .copy_attached_among_in(&mut tx, &ids, w.campus)
        .await
        .unwrap_err();
    assert_eq!(refused.code(), "files.file_not_found", "nobody attached them");
    let twice = [ids[0], ids[1], ids[2], ids[0]];
    let attached = w
        .files
        .attach_among_in(&mut tx, &twice, "testing.docs", None)
        .await
        .unwrap();
    assert_eq!(attached.len(), 3);
    let copies = w
        .files
        .copy_attached_among_in(&mut tx, &twice, w.campus)
        .await
        .unwrap();
    tx.commit().await.unwrap();
    assert_eq!(copies.len(), 3);
    for (source, copy) in &copies {
        let source = &attached[source];
        assert_ne!(copy.id, source.id);
        assert_eq!(
            (&copy.name, copy.size, copy.attached),
            (&source.name, source.size, true)
        );
    }
    assert_eq!(
        w.files.quota(&w.ana, w.campus).await.unwrap().used_bytes - used,
        18,
        "each counts"
    );
    assert_eq!(
        w.count("select count(*) from {s}.blob").await,
        3,
        "the content is kept once"
    );
    let mut tx = w.db.begin().await.unwrap();
    let none = w.files.attach_among_in(&mut tx, &[], "testing.docs", None).await;
    assert!(none.unwrap().is_empty());
    tx.rollback().await.unwrap();
    w.drop().await;
}

#[tokio::test]
async fn the_files_of_a_component_go_once_it_is_uninstalled_and_not_before() {
    let w = world().await;
    let schema = w.db.prefix().schema("testing");
    let statement = |text: String| sqlx::raw_sql(sqlx::AssertSqlSafe(text)).execute(w.db.pool());
    statement(format!("create schema {schema}")).await.unwrap();
    w.attached_in(w.campus, "kept.txt", b"while its tables are there")
        .await;
    w.upload("pending.txt", b"never attached").await;
    w.files.sync_declarations(&[]).await.unwrap();
    assert_eq!(
        w.files.forget_uninstalled().await.unwrap(),
        0,
        "a component out of the build may come back"
    );
    statement(format!("drop schema {schema}")).await.unwrap();
    assert_eq!(w.files.forget_uninstalled().await.unwrap(), 2);
    assert_eq!(w.files.quota(&w.ana, w.campus).await.unwrap().used_bytes, 0);
    assert_eq!(w.count("select count(*) from {s}.area").await, 0);
    assert_eq!(w.count("select count(*) from {s}.upload").await, 0);
    assert_eq!(
        w.count("select count(*) from {s}.trash").await,
        2,
        "their content leaves the store with the next purges"
    );
    w.drop().await;
}
