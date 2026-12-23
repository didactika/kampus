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
//! The headers content is served with: how the name of a file reaches the browser.

use kampus_files::support::headers::disposition;

#[test]
fn a_name_reaches_the_browser_whole_whatever_its_letters() {
    assert_eq!(
        disposition("the \"plan\".pdf", "application/pdf"),
        "inline; filename=\"the _plan_.pdf\""
    );
    assert_eq!(
        disposition("evaluaci\u{f3}n n.\u{ba} 1.pdf", "application/pdf"),
        "inline; filename=\"evaluaci_n n._ 1.pdf\"; filename*=UTF-8''evaluaci%C3%B3n%20n.%C2%BA%201.pdf"
    );
    assert_eq!(
        disposition("p\u{e1}gina.html", "text/html"),
        "attachment; filename=\"p_gina.html\"; filename*=UTF-8''p%C3%A1gina.html"
    );
}
