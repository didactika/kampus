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
//! A store that takes connections and never answers: its operations fail in a bounded time.

use std::time::Duration;

use kampus_common::ErrorKind;
use kampus_storage::{Storage, StorageKey};
use kampus_storage_opendal::{OpendalStorage, S3Config};

/// The time runs by itself while nothing else happens, so the test does not wait for the limits.
#[tokio::test(start_paused = true)]
async fn a_store_that_never_answers_fails_instead_of_holding_whoever_waits() {
    let silent = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = silent.local_addr().unwrap();
    tokio::spawn(async move {
        let mut held = Vec::new();
        while let Ok((connection, _)) = silent.accept().await {
            held.push(connection);
        }
    });
    let storage = OpendalStorage::s3(&S3Config {
        endpoint: Some(format!("http://{address}")),
        region: "us-east-1".into(),
        bucket: "silent".into(),
        root: "/".into(),
        access_key_id: "key".into(),
        secret_access_key: "secret".into(),
        public_url: None,
    })
    .unwrap();
    let key = StorageKey::new("a/blob").unwrap();
    let answer = tokio::time::timeout(Duration::from_secs(600), storage.head(&key)).await;
    let failed = answer.expect("the store gives up long before").unwrap_err();
    assert_eq!(failed.kind(), ErrorKind::Unavailable);
}
