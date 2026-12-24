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


/**
 * The Next.js configuration of the web client: a standalone server, the design system compiled from the workspace, the
 * addresses that changed, and the security headers of every page.
 */

import path from "node:path";

import type { NextConfig } from "next";

import PACKAGES from "./src/plugins/packages.generated.json" with { type: "json" };

/** The address of a course in the administration, told apart from its other pages by the shape of an identifier. */
const ADMIN_COURSE = "/admin/courses/:course([0-9a-f]{8}-[0-9a-f-]{27})";

/** The addresses that changed, with the tab they asked for and where each leads now; the first that matches wins. */
const MOVED: readonly { readonly from: string; readonly tab?: string; readonly to: string }[] = [
  { from: ADMIN_COURSE, tab: "roles", to: "/courses/:course/permissions" },
  { from: ADMIN_COURSE, tab: "permissions", to: "/courses/:course/permissions" },
  { from: ADMIN_COURSE, tab: "activity", to: "/courses/:course/log" },
  { from: ADMIN_COURSE, to: "/courses/:course/settings" },
  { from: "/courses/:course/content", to: "/courses/:course?edit" },
];

const config: NextConfig = {
  output: "standalone",
  outputFileTracingRoot: path.resolve(process.cwd(), ".."),
  // The design system, the types of the API and the web parts of the plugins are compiled with the client.
  transpilePackages: ["@kampus/ui", "@kampus/sdk", ...PACKAGES],
  poweredByHeader: false,
  reactStrictMode: true,
  async redirects() {
    return MOVED.map(({ from, tab, to }) => ({ source: from, has: tab ? [{ type: "query" as const, key: "tab", value: tab }] : undefined, destination: to, permanent: false }));
  },
  async headers() {
    return [
      {
        source: "/:path*",
        headers: [
          { key: "X-Content-Type-Options", value: "nosniff" },
          { key: "Referrer-Policy", value: "same-origin" },
          { key: "X-Frame-Options", value: "DENY" },
          { key: "Cross-Origin-Opener-Policy", value: "same-origin" },
          { key: "Strict-Transport-Security", value: "max-age=63072000" },
          { key: "Permissions-Policy", value: "camera=(), microphone=(), geolocation=()" },
        ],
      },
    ];
  },
};

export default config;
