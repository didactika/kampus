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
// @package   web
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

"use client";

/**
 * The link of every button and menu with an address. A page of the client is opened in place and read ahead; what the
 * API answers, such as a file made to be saved or the start of a sign-in, is an address for the browser, asked for only
 * when it is pressed.
 */

import Link from "next/link";
import type { ComponentProps } from "react";

/** The props of `AddressLink`, those of a link. */
export type AddressLinkProps = ComponentProps<typeof Link>;

/** `<AddressLink href="/api/v1/…">` */
export function AddressLink(props: AddressLinkProps) {
  const { href, prefetch, replace, scroll, shallow, onNavigate, ...rest } = props;
  return typeof href === "string" && href.startsWith("/api/") ? <a {...rest} href={href} /> : <Link {...props} />;
}
