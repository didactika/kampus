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
// @package   kampus-activity-forum
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! Many people write at once: each message is there once, and each limit holds.

use axum::http::StatusCode;
use serde_json::json;

use super::support::site::site;
use super::world::{answers, forum, learners, listed, messages, read, start, starts, texts};

#[tokio::test]
async fn messages_written_at_once_come_one_after_another() {
    let site = site().await;
    let course = site.course("T1").await;
    let people = learners(&site, &course, ["lea", "tom", "ana", "leo"]).await;
    let module = forum(&site, &course, json!({})).await;
    let discussion = start(&site, &module, &site.admin, "All at once").await;
    let mut writing = Vec::new();
    for person in &people {
        for _ in 0..4 {
            let body = json!({ "body": "<p>Me!</p>" });
            writing.push(answers(&site, &discussion, &person.session, body));
        }
    }
    for answer in futures(writing).await {
        answer.ok();
    }
    let page = messages(&site, &discussion, &site.admin, "limit=50").await;
    let mut ids = texts(&page["items"], "id");
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), 16);
    assert_eq!(page["discussion"]["answers"], 16);
    site.drop().await;
}

#[tokio::test]
async fn the_limits_hold_when_somebody_sends_twice_at_once() {
    let site = site().await;
    let course = site.course("T2").await;
    let [lea] = learners(&site, &course, ["lea"]).await;
    let module = forum(&site, &course, json!({ "one_each": true })).await;
    let sent = futures(
        (0..4)
            .map(|_| starts(&site, &module, &lea.session, "Mine"))
            .collect(),
    )
    .await;
    let made = sent.iter().filter(|a| a.status == StatusCode::CREATED).count();
    assert_eq!(made, 1, "{sent:?}");
    assert_eq!(listed(&site, &module, &lea.session).await["total"], 1);
    site.drop().await;
}

#[tokio::test]
async fn the_only_discussion_is_made_once() {
    let site = site().await;
    let course = site.course("T3").await;
    let [lea] = learners(&site, &course, ["lea"]).await;
    let module = forum(&site, &course, json!({ "kind": "single" })).await;
    let found = futures((0..6).map(|_| read(&site, &module, &lea.session)).collect()).await;
    let first = &found[0]["main"];
    assert_eq!(first.as_array().unwrap().len(), 1);
    assert!(found.iter().all(|forum| &forum["main"] == first));
    site.drop().await;
}

/// Runs some things at once, in the same task.
async fn futures<T>(all: Vec<impl Future<Output = T>>) -> Vec<T> {
    let mut all: Vec<_> = all.into_iter().map(Box::pin).collect();
    let mut done: Vec<Option<T>> = all.iter().map(|_| None).collect();
    std::future::poll_fn(|context| {
        let mut waiting = false;
        for (one, done) in all.iter_mut().zip(&mut done) {
            if done.is_none() {
                match one.as_mut().poll(context) {
                    std::task::Poll::Ready(value) => *done = Some(value),
                    std::task::Poll::Pending => waiting = true,
                }
            }
        }
        if waiting {
            std::task::Poll::Pending
        } else {
            std::task::Poll::Ready(())
        }
    })
    .await;
    done.into_iter().flatten().collect()
}
