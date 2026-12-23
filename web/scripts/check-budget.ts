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
 * Checks how much JavaScript each page of a production build loads before it can be used, compressed as a server sends
 * it, against the budget of `bundle-budget.json`: what every page loads, and the most each group of pages may add up
 * to. What is loaded later, when it is shown, does not count. Run with `npm run budget -w @kampus/web` after a build;
 * `--report` only tells the sizes.
 */

import { readFileSync, readdirSync } from "node:fs";
import path from "node:path";
import { gzipSync } from "node:zlib";

const web = path.resolve(import.meta.dirname, "..");
const built = path.join(web, ".next");

/** The budget: the most kilobytes of the pages whose address starts with a prefix; the longest prefix wins. */
interface Budget {
  readonly pages: Readonly<Record<string, number>>;
}

/** What the build says of the client side of a page. */
interface Manifest {
  readonly entryJSFiles: Readonly<Record<string, readonly string[]>>;
}

/** The files under a folder with an ending. */
function under(folder: string, ending: string): string[] {
  return readdirSync(folder, { recursive: true, encoding: "utf8" })
    .filter((file) => file.endsWith(ending))
    .map((file) => path.join(folder, file));
}

/** The address of a page from its place in the build, without the groups of routes. */
function addressOf(file: string): string {
  const place = path.relative(path.join(built, "server/app"), path.dirname(file)).split(path.sep);
  return `/${place.filter((part) => part && !/^\(.*\)$/.test(part)).join("/")}`;
}

/** The client manifest of a page, which the build writes as a script that fills a global. */
function manifestOf(file: string): Manifest | undefined {
  const global: { __RSC_MANIFEST?: Record<string, Manifest> } = {};
  new Function("globalThis", readFileSync(file, "utf8"))(global);
  return Object.values(global.__RSC_MANIFEST ?? {})[0];
}

const sizes = new Map<string, number>();

/** The compressed size of a file of the build, in bytes. */
function sizeOf(file: string): number {
  const known = sizes.get(file);
  if (known !== undefined) return known;
  const size = gzipSync(readFileSync(path.join(built, file)), { level: 6 }).length;
  sizes.set(file, size);
  return size;
}

const { rootMainFiles } = JSON.parse(readFileSync(path.join(built, "build-manifest.json"), "utf8")) as { rootMainFiles: readonly string[] };
const budget = JSON.parse(readFileSync(path.join(web, "bundle-budget.json"), "utf8")) as Budget;

const pages = under(path.join(built, "server/app"), "page_client-reference-manifest.js")
  .map((file) => {
    const files = new Set([...rootMainFiles, ...Object.values(manifestOf(file)?.entryJSFiles ?? {}).flat()]);
    return { address: addressOf(file), kilobytes: Math.round([...files].reduce((sum, one) => sum + sizeOf(one), 0) / 1024) };
  })
  .filter((page) => !page.address.startsWith("/_"))
  .sort((a, b) => b.kilobytes - a.kilobytes);
if (!pages.length) throw new Error("there is no production build to measure: run npm run build -w @kampus/web first");

const over: string[] = [];
for (const { address, kilobytes } of pages) {
  const prefix = Object.keys(budget.pages)
    .filter((one) => address === one || one === "/" || address.startsWith(`${one}/`))
    .sort((a, b) => b.length - a.length)[0];
  const most = prefix ? budget.pages[prefix] : undefined;
  const excess = most !== undefined && kilobytes > most;
  if (excess) over.push(`${address} loads ${kilobytes} kB of JavaScript, over its budget of ${most} kB`);
  console.log(`${String(kilobytes).padStart(5)} kB  ${most === undefined ? "" : `of ${most}`.padEnd(7)} ${address}${excess ? "  OVER" : ""}`);
}
if (over.length && !process.argv.includes("--report")) {
  console.error(`\n${over.join("\n")}\nLoad what is heavy when it is shown (next/dynamic), or change web/bundle-budget.json and say why.`);
  process.exit(1);
}
