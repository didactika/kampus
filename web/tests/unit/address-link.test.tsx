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

/** The link of buttons: a page is read ahead, and what the API answers only when it is pressed. */

import type { ReactNode } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { expect, it, vi } from "vitest";

import { AddressLink } from "../../src/features/shell/AddressLink";

vi.mock("next/link", () => ({ default: ({ href, children }: { readonly href: string; readonly children: ReactNode }) => <a href={href} data-page="">{children}</a> }));

it("opens the pages of the client in place", () => {
  expect(renderToStaticMarkup(<AddressLink href="/courses">Courses</AddressLink>)).toBe('<a href="/courses" data-page="">Courses</a>');
});

it("leaves what the API answers to the browser, and does not ask for it before", () => {
  expect(renderToStaticMarkup(<AddressLink href="/api/v1/a/archive" prefetch>All</AddressLink>)).toBe('<a href="/api/v1/a/archive">All</a>');
});
