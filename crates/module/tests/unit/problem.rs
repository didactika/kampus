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
// @package   kampus-module
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! Problem details: what callers are told of an error, and when to try again.

use axum::http::StatusCode;
use axum::http::header::RETRY_AFTER;
use kampus_common::{Error, ErrorKind};
use kampus_module::http::{problem, problem_as};

#[test]
fn a_rate_limit_says_when_to_try_again() {
    let error = Error::new(ErrorKind::RateLimited, "testing.too_many").with_param("retry_after", "42");
    let answer = problem(&error);
    assert_eq!(answer.status(), StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(answer.headers()[RETRY_AFTER], "42");
    let other = problem(&Error::conflict("testing.taken").with_param("retry_after", "42"));
    assert!(!other.headers().contains_key(RETRY_AFTER));
}

#[test]
fn a_problem_keeps_the_status_it_is_given() {
    let answer = problem_as(
        &Error::not_found("testing.method_not_allowed"),
        StatusCode::METHOD_NOT_ALLOWED,
    );
    assert_eq!(answer.status(), StatusCode::METHOD_NOT_ALLOWED);
}

#[test]
fn the_causes_of_an_error_are_for_the_log_only() {
    let error = Error::unavailable("testing.down").with_source(std::io::Error::other("connection refused"));
    assert!(!error.to_string().contains("connection refused"));
    assert_eq!(
        error.with_causes(),
        "unavailable: testing.down: connection refused"
    );
}
