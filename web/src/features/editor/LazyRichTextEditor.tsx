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
 * The rich editor, loaded only where a text is written: it is much larger than a page that only reads one. Until it
 * comes its place is kept.
 */

import Skeleton from "@mui/material/Skeleton";
import dynamic from "next/dynamic";

import type { ContentEditorProps } from "./ContentEditor";
import type { RichTextEditorProps } from "./RichTextEditor";

/** `<RichTextEditor value={html} onChange={setHtml} label="Text" />` */
export const RichTextEditor = dynamic<RichTextEditorProps>(() => import("./RichTextEditor").then((editor) => editor.RichTextEditor), {
  ssr: false,
  loading: () => <Skeleton variant="rounded" height={120} />,
});

/** `<ContentEditor value={html} onChange={setHtml} label="Text" scope={module.scope} />` */
export const ContentEditor = dynamic<ContentEditorProps>(() => import("./ContentEditor").then((editor) => editor.ContentEditor), {
  ssr: false,
  loading: () => <Skeleton variant="rounded" height={180} />,
});
