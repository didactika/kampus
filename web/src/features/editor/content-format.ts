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
// @package   web/src
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

/**
 * The files inside the text of a teacher. The server keeps each by its identifier, `kampus-file:<id>`, never by an
 * address; whoever shows the text asks for links of a few minutes and puts them in place.
 */

/** What the address of a file inside a text starts with. */
export const FILE_SCHEME = "kampus-file:";

/** The attribute the editor writes the address of a file in: with `src` the browser would go for it at once. */
export const DORMANT = "data-src";

/** `asKept(html)`: a text as the editor writes it, with each file where the text keeps it. */
export function asKept(html: string): string {
  return html.replaceAll(` ${DORMANT}="${FILE_SCHEME}`, ` src="${FILE_SCHEME}`);
}

/** The attributes of a text that name a file. */
const NAMED = /\b(src|href)="kampus-file:([0-9a-f-]{36})"/g;

/** The elements a file is shown with. */
export const TAGS = ["img", "video", "audio"] as const;

/** `tagOf("image/png")`: the element that shows a file of a media type inside a text, or none when it is linked. */
export function tagOf(mediaType: string): (typeof TAGS)[number] | null {
  if (mediaType.startsWith("image/")) return "img";
  if (mediaType.startsWith("video/")) return "video";
  if (mediaType.startsWith("audio/")) return "audio";
  return null;
}

/** The file an address names, or none. */
export function fileOf(address: string | null | undefined): string | null {
  return address?.startsWith(FILE_SCHEME) ? address.slice(FILE_SCHEME.length) : null;
}

/** `filesIn(html)`: the files a text names, once each. */
export function filesIn(html: string): readonly string[] {
  return [...new Set([...html.matchAll(NAMED)].map((found) => found[2] as string))];
}

/** An address as the value of an attribute. */
const escaped = (address: string) => address.replaceAll("&", "&amp;").replaceAll('"', "&quot;");

/**
 * `withLinks(html, links)`: a text with a link in the place of each file. A file without one, because it has not come
 * yet or the person may not read it, loads nothing: a picture then shows its description.
 */
export function withLinks(html: string, links: ReadonlyMap<string, string>): string {
  return html.replace(NAMED, (_, attribute: string, file: string) => {
    const link = links.get(file);
    // A link to a file keeps being one before its address comes: pressing it asks for a fresh one.
    const address = link ? ` ${attribute}="${escaped(link)}"` : attribute === "href" ? ' href="#"' : "";
    return `data-file="${file}"${address}`;
  });
}
