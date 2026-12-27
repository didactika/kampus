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

/** The thumbnail of a file, once the API has made it; the icon of its type until then, or when it has none. */

import Box from "@mui/material/Box";
import { useEffect, useState } from "react";

import { Icon } from "@kampus/ui";

import { browserApi } from "../../api/browser";

/** How often a thumbnail being made is asked for again, and how many times. */
const EVERY = 1500;
const TIMES = 8;

/** The types a thumbnail is made of. Of any other, none is asked for: the API would refuse. */
const PICTURED: ReadonlySet<string> = new Set(["image/png", "image/jpeg", "image/gif", "image/webp"]);

/** `<FileThumbnail file={file.id} type={file.media_type} name="photo.png" size={64} />` */
export function FileThumbnail({ file, type, name, size = 56 }: { readonly file: string; readonly type: string; readonly name: string; readonly size?: number }) {
  const [url, setUrl] = useState<string | null>(null);
  useEffect(() => {
    if (!PICTURED.has(type)) return undefined;
    let current = true;
    let timer: ReturnType<typeof setTimeout> | undefined;
    const ask = (left: number) => {
      browserApi<{ readonly state: string; readonly url: string | null }>(`/files/files/${file}/conversions/thumbnail`)
        .then((conversion) => {
          if (!current) return;
          if (conversion.url) setUrl(conversion.url);
          else if (conversion.state === "queued" && left > 0) timer = setTimeout(() => ask(left - 1), EVERY);
        })
        .catch(() => undefined);
    };
    ask(TIMES);
    return () => {
      current = false;
      if (timer) clearTimeout(timer);
    };
  }, [file, type]);
  return (
    <Box sx={{ inlineSize: size, blockSize: size, borderRadius: "var(--k-shape-borderRadius)", overflow: "hidden", display: "grid", placeItems: "center", bgcolor: "action.hover", flexShrink: 0 }}>
      {url ? <Box component="img" src={url} alt={name} sx={{ inlineSize: "100%", blockSize: "100%", objectFit: "cover" }} /> : <Icon name="description" />}
    </Box>
  );
}
