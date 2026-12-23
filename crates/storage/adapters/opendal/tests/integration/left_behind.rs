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

//! What a process that stopped halfway leaves on the local disk: the store deletes it when it opens, once it is old
//! enough that nobody is writing it.

use std::fs::{self, File};
use std::time::{Duration, SystemTime};

use bytes::Bytes;
use kampus_storage::{Storage, StorageKey, sha256};
use kampus_storage_opendal::OpendalStorage;

#[tokio::test]
async fn opening_the_store_deletes_only_content_left_halfway_for_more_than_a_day() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().to_str().unwrap();
    let key = StorageKey::new("ab/whole").unwrap();
    let content = Bytes::from_static(b"whole");
    let store = OpendalStorage::local(path).unwrap();
    store.put(&key, content.clone(), sha256(&content)).await.unwrap();
    let writing = root.path().join(".incoming");
    fs::create_dir_all(&writing).unwrap();
    let left = |name: &str, hours: u64| {
        let file = writing.join(name);
        fs::write(&file, b"half").unwrap();
        aged(&file, hours);
        file
    };
    let (old, recent) = (left("old", 25), left("recent", 23));
    aged(&root.path().join("ab/whole"), 24 * 30);

    let store = OpendalStorage::local(path).unwrap();
    assert!(!old.exists(), "nobody writes it any more");
    assert!(recent.exists(), "another process may be writing it");
    assert_eq!(store.get(&key).await.unwrap(), content);
}

#[test]
fn a_store_nothing_was_written_to_opens() {
    let root = tempfile::tempdir().unwrap();
    OpendalStorage::local(root.path().join("new").to_str().unwrap()).unwrap();
}

/// Makes a file look as last written some hours ago.
fn aged(file: &std::path::Path, hours: u64) {
    File::options()
        .write(true)
        .open(file)
        .unwrap()
        .set_modified(SystemTime::now() - Duration::from_hours(hours))
        .unwrap();
}
