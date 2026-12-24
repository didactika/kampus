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

//! What a plugin may ask for.

use kampus_plugin_host::Capability;
use kampus_plugin_host::manifest::capability::{CapabilityRisk, is_public_name};

#[test]
fn every_capability_is_written_as_it_is_read() {
    for (text, risk) in [
        ("storage", CapabilityRisk::Low),
        ("events", CapabilityRisk::Low),
        ("jobs", CapabilityRisk::Low),
        ("listen", CapabilityRisk::Medium),
        ("files", CapabilityRisk::Medium),
        ("read:courses", CapabilityRisk::Medium),
        ("read:people", CapabilityRisk::High),
        ("http:api.example.org", CapabilityRisk::High),
    ] {
        let capability: Capability = text.parse().unwrap();
        assert_eq!((capability.to_string().as_str(), capability.risk()), (text, risk));
    }
    for text in [
        "",
        "sql",
        "Storage",
        "read:grades",
        "http:",
        "http:*",
        "http:*.example.org",
    ] {
        assert_eq!(
            text.parse::<Capability>().unwrap_err().code(),
            "plugins.capability_unknown",
            "{text}"
        );
    }
}

#[test]
fn a_host_is_a_name_of_the_internet_written_whole() {
    for host in [
        "example.org",
        "api.v2.example.org",
        "xn--espaa-rta.example",
        "a-b.example.org",
    ] {
        assert!(is_public_name(host), "{host}");
    }
    for host in [
        "localhost",
        "example",
        "API.example.org",
        "example.org.",
        ".example.org",
        "exa mple.org",
        "example.org:8443",
        "example.org/path",
        "user@example.org",
        "-a.example.org",
        "127.0.0.1",
        "169.254.169.254",
        "0x7f.0.0.1",
        "[::1]",
        "db.internal",
        "printer.local",
        "metadata.google.internal",
        "app.localhost",
        "españa.example.org",
    ] {
        assert!(!is_public_name(host), "{host}");
    }
}
