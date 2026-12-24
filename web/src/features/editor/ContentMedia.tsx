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

/** A picture, a sound or a video inside a text being written: kept by its file, shown by a link made for who writes. */

import Box from "@mui/material/Box";
import Skeleton from "@mui/material/Skeleton";
import { Node, NodeViewWrapper, ReactNodeViewRenderer, type NodeViewProps } from "@tiptap/react";

import { signedUrl } from "../files/signed-url";
import { useRead } from "../shell/useRead";
import { DORMANT, FILE_SCHEME, fileOf, TAGS } from "./content-format";

/** The file as it is seen while the text is written. */
function MediaView({ node, selected }: NodeViewProps) {
  const { tag, file, alt } = node.attrs as { readonly tag: (typeof TAGS)[number]; readonly file: string; readonly alt: string };
  const { data: url } = useRead(file, signedUrl);
  const look = { display: "block", maxInlineSize: "100%", maxBlockSize: 360, borderRadius: "var(--k-shape-borderRadius)", outline: selected ? 3 : 0, outlineStyle: "solid", outlineColor: "primary.main", outlineOffset: 2 };
  return (
    <Box component={NodeViewWrapper} data-drag-handle sx={{ my: 1 }}>
      {!url ? (
        <Skeleton variant="rounded" height={tag === "audio" ? 48 : 180} />
      ) : tag === "img" ? (
        <Box component="img" src={url} alt={alt} sx={look} />
      ) : (
        <Box component={tag} src={url} controls preload="metadata" aria-label={alt} sx={{ ...look, inlineSize: "100%" }} />
      )}
    </Box>
  );
}

/** The attributes of an element that shows a file: a picture says what it shows in `alt`, the others in `title`. */
function read(element: HTMLElement) {
  const file = fileOf(element.getAttribute("src") ?? element.getAttribute(DORMANT));
  const tag = element.tagName.toLowerCase();
  return file ? { tag, file, alt: element.getAttribute(tag === "img" ? "alt" : "title") ?? "", width: element.getAttribute("width") } : false;
}

/** The extension of the editor that keeps them. */
export const ContentMedia = Node.create({
  name: "contentMedia",
  group: "block",
  atom: true,
  draggable: true,
  addAttributes: () => ({ tag: { default: "img" }, file: { default: null }, alt: { default: "" }, width: { default: null } }),
  parseHTML: () => TAGS.map((tag) => ({ tag, getAttrs: read })),
  renderHTML: ({ node }) => {
    const { tag, file, alt, width } = node.attrs as { readonly tag: string; readonly file: string; readonly alt: string; readonly width: string | null };
    const address = { [DORMANT]: `${FILE_SCHEME}${file}` };
    return tag === "img" ? ["img", { ...address, alt, ...(width ? { width } : {}) }] : [tag, { ...address, title: alt, controls: "" }];
  },
  addNodeView: () => ReactNodeViewRenderer(MediaView),
});
