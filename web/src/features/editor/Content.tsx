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

"use client";

/**
 * The text of a teacher as the reader sees it: rich text with headings, tables, pictures, sounds, videos and files
 * inside. The text shows at once, and what its files load comes with links made for the reader.
 */

import { useMemo, type MouseEvent } from "react";

import { linksTo } from "../files/links";
import { signedUrl } from "../files/signed-url";
import { useAction } from "../shell/useAction";
import { useRead } from "../shell/useRead";
import { filesIn, withLinks } from "./content-format";
import { CONTENT_LOOK, RichText, type RichTextProps } from "./RichText";

/** No file has its link yet. */
const NONE: ReadonlyMap<string, string> = new Map();

/** `<Content html={settings.content} />` */
export function Content({ html, sx, ...rest }: RichTextProps) {
  const { run } = useAction();
  const files = useMemo(() => filesIn(html).join(","), [html]);
  const { data } = useRead(files || null, (asked) => linksTo(asked.split(",")));
  const shown = useMemo(() => withLinks(html, data ? new Map(data.map((link) => [link.file, link.url])) : NONE), [html, data]);
  // The link of a file may have ended since the page was read, so pressing one asks for another.
  const open = (event: MouseEvent) => {
    const file = (event.target as Element).closest("a[data-file]")?.getAttribute("data-file");
    if (!file) return;
    event.preventDefault();
    void run(async () => void window.open(await signedUrl(file), "_blank", "noopener"));
  };
  return <RichText {...rest} html={shown} onClick={open} sx={[CONTENT_LOOK, ...(Array.isArray(sx) ? sx : [sx])]} />;
}
