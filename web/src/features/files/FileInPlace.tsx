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

/** A file shown in the page, when a browser can: a picture, a video, a sound, a document or a plain text. */

import Box from "@mui/material/Box";

import { Loading } from "@kampus/ui";

import { useI18n } from "../../i18n/I18nProvider";
import { useRead } from "../shell/useRead";
import { signedUrl } from "./signed-url";
import type { FileView } from "./upload";

/** What a browser shows in place. */
export type Shown = "image" | "video" | "audio" | "document" | "text";

/** `shownAs(file.media_type)`: how a file is shown in place; nothing for one a browser only saves. */
export function shownAs(type: string): Shown | undefined {
  if (type === "application/pdf") return "document";
  if (type === "text/plain") return "text";
  if (type === "image/svg+xml") return undefined;
  return (["image", "video", "audio"] as const).find((kind) => type.startsWith(`${kind}/`));
}

/** Whether a link is of the store of files and not of the campus, which never shows a document inside a page. */
const ofStore = (url: string) => new URL(url, window.location.href).origin !== window.location.origin;

/** `<FileInPlace file={file} as="image" />`: a file in place, once the link that reads it is made. */
export function FileInPlace({ file, as }: { readonly file: Pick<FileView, "id" | "name">; readonly as: Shown }) {
  const { t } = useI18n();
  const { data: url, failure } = useRead(file.id, signedUrl);
  if (failure) return null;
  if (!url) return <Loading label={t("loading")} />;
  if (as === "image") return <Box component="img" src={url} alt={file.name} sx={{ display: "block", maxInlineSize: "100%", maxBlockSize: "70vh", borderRadius: "var(--k-shape-borderRadius)" }} />;
  if (as === "document" || as === "text") {
    const height = as === "text" ? "16rem" : { xs: "60vh", md: "75vh" };
    // A browser draws the text of a document black, whatever the scheme of the page.
    return ofStore(url) ? <Box component="iframe" src={url} title={file.name} sx={{ display: "block", border: 0, inlineSize: "100%", blockSize: height, colorScheme: "light", bgcolor: "common.white", borderRadius: "var(--k-shape-borderRadius)" }} /> : null;
  }
  return <Box component={as} controls preload="metadata" src={url} aria-label={file.name} sx={{ display: "block", inlineSize: "100%", maxBlockSize: "70vh", borderRadius: "var(--k-shape-borderRadius)" }} />;
}
