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

//! Requests to the internet: only well-written ones, only to hosts declared, and never into the network of the campus.

use std::collections::BTreeSet;
use std::net::SocketAddr;
use std::sync::Arc;

use async_trait::async_trait;
use kampus_plugin_host::outbound::{MAX_BODY, Outbound, Request, Resolver};

/// A host with the addresses a test says.
struct Leads(Vec<&'static str>);

#[async_trait]
impl Resolver for Leads {
    async fn addresses(&self, _: &str) -> std::io::Result<Vec<SocketAddr>> {
        Ok(self.0.iter().map(|a| a.parse().expect("an address")).collect())
    }
}

/// The hosts a plugin may reach.
fn hosts() -> BTreeSet<String> {
    BTreeSet::from(["api.example.org".to_owned()])
}

/// A request without anything special.
fn request() -> Request {
    Request::check(&hosts(), "GET", "https://api.example.org/v1", &[], Vec::new()).unwrap()
}

#[tokio::test]
async fn a_name_that_leads_inside_is_refused_even_among_others() {
    for addresses in [
        vec!["127.0.0.1:443"],
        vec!["10.0.0.5:443"],
        vec!["172.16.3.4:443"],
        vec!["192.168.1.1:443"],
        vec!["169.254.169.254:443"],
        vec!["100.64.0.1:443"],
        vec!["0.0.0.0:443"],
        vec!["[::1]:443"],
        vec!["[::ffff:127.0.0.1]:443"],
        vec!["[fd00::1]:443"],
        vec!["[fe80::1]:443"],
        vec!["[64:ff9b::a00:1]:443"],
        vec!["93.184.216.34:443", "10.0.0.5:443"],
    ] {
        let sent = Outbound::new(Arc::new(Leads(addresses.clone())))
            .send(request())
            .await;
        assert_eq!(sent.unwrap_err().code(), "http.address_refused", "{addresses:?}");
    }
    let nowhere = Outbound::new(Arc::new(Leads(Vec::new()))).send(request()).await;
    assert_eq!(nowhere.unwrap_err().code(), "http.unreachable");
}

#[test]
fn a_request_is_checked_before_it_is_sent() {
    let check = |method: &str, headers: &[(&str, &str)], body: usize| {
        let headers: Vec<(String, String)> = headers
            .iter()
            .map(|(n, v)| ((*n).to_owned(), (*v).to_owned()))
            .collect();
        Request::check(
            &hosts(),
            method,
            "https://api.example.org/v1",
            &headers,
            vec![0; body],
        )
    };
    assert!(
        check(
            "POST",
            &[("content-type", "application/json"), ("x-key", "value")],
            10
        )
        .is_ok()
    );
    for (method, headers, body, field) in [
        ("CONNECT", vec![], 0, "method"),
        ("get", vec![], 0, "method"),
        ("GET", vec![("Host", "other.example.org")], 0, "headers"),
        ("GET", vec![("Transfer-Encoding", "chunked")], 0, "headers"),
        ("GET", vec![("Content-Length", "3")], 0, "headers"),
        ("GET", vec![("X-Forwarded-For", "10.0.0.1")], 0, "headers"),
        ("GET", vec![("x-a", "b\r\nx-c: d")], 0, "headers"),
        ("GET", vec![("x a", "b")], 0, "headers"),
        ("POST", vec![], MAX_BODY + 1, "body"),
    ] {
        let error = check(method, &headers, body).unwrap_err();
        assert_eq!(
            (error.code(), error.fields()[0].field.as_str()),
            ("http.invalid", field)
        );
    }
}
