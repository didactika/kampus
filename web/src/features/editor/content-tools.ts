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
 * What the editor of content adds to that of rich text: headings, a line, tables, and pictures and files, which are
 * sent as they are added.
 */

import { TableKit } from "@tiptap/extension-table";
import type { AnyExtension, Editor } from "@tiptap/react";
import StarterKit from "@tiptap/starter-kit";

import { FILE_SCHEME, tagOf } from "./content-format";
import { ContentMedia } from "./ContentMedia";
import type { EditorButton } from "./registry";

/** The levels of the headings of a text: the title of the page is the first. */
const LEVELS = [2, 3, 4] as const;

/** The extensions of the editor of content. */
export const CONTENT_EXTENSIONS: readonly AnyExtension[] = [
  StarterKit.configure({
    heading: { levels: [...LEVELS] },
    link: { openOnClick: false, autolink: true, isAllowedUri: (address, { defaultValidate }) => address.startsWith(FILE_SCHEME) || defaultValidate(address) },
  }),
  TableKit.configure({ table: { resizable: false } }),
  ContentMedia,
];

/** What may be done to the table the cursor is in. */
const TABLE = {
  "editor.table.row": (e: Editor) => e.chain().focus().addRowAfter().run(),
  "editor.table.column": (e: Editor) => e.chain().focus().addColumnAfter().run(),
  "editor.table.row.delete": (e: Editor) => e.chain().focus().deleteRow().run(),
  "editor.table.column.delete": (e: Editor) => e.chain().focus().deleteColumn().run(),
  "editor.table.delete": (e: Editor) => e.chain().focus().deleteTable().run(),
} as const;

/** A heading of a level. */
const heading = (level: 2 | 3): EditorButton => ({
  name: `heading${level}`,
  icon: `format_h${level}`,
  label: `editor.heading.${level}`,
  active: (e) => e.isActive("heading", { level }),
  run: (e) => void e.chain().focus().toggleHeading({ level }).run(),
});

/** A file as it was kept, to put in a text. */
export interface Added {
  readonly id: string;
  readonly name: string;
  readonly media_type: string;
}

/** Puts a file where the cursor is: seen in place when the browser shows it, linked by its name otherwise. */
export function insertFile(editor: Editor, file: Added, alt = ""): void {
  const tag = tagOf(file.media_type);
  const chain = editor.chain().focus();
  if (tag) {
    chain.insertContent([{ type: "contentMedia", attrs: { tag, file: file.id, alt: alt || (tag === "img" ? "" : file.name) } }, { type: "paragraph" }]).run();
  } else {
    chain.insertContent([{ type: "text", text: file.name, marks: [{ type: "link", attrs: { href: `${FILE_SCHEME}${file.id}` } }] }, { type: "text", text: " " }]).run();
  }
}

/** The buttons of the editor of content; `choose` asks for a file of some types, sends it and puts it in the text. */
export function contentButtons(choose: (accept: string) => void): readonly EditorButton[] {
  return [
    heading(2),
    heading(3),
    { name: "rule", icon: "horizontal_rule", label: "editor.rule", active: () => false, run: (e) => void e.chain().focus().setHorizontalRule().run() },
    {
      name: "table",
      icon: "table",
      label: "editor.table",
      active: (e) => e.isActive("table"),
      run: async (e, _, pick) => {
        if (!e.isActive("table")) {
          e.chain().focus().insertTable({ rows: 3, cols: 3, withHeaderRow: true }).run();
          return;
        }
        const chosen = await pick(Object.keys(TABLE));
        if (chosen) TABLE[chosen as keyof typeof TABLE](e);
      },
    },
    {
      name: "picture",
      icon: "image",
      label: "editor.picture",
      active: (e) => e.isActive("contentMedia"),
      run: async (e, ask) => {
        if (!e.isActive("contentMedia")) {
          choose("image/*");
          return;
        }
        // On one already in the text, the button changes what it says to whoever does not see it.
        const alt = await ask("editor.picture.alt", String(e.getAttributes("contentMedia")["alt"] ?? ""));
        if (alt !== null) e.chain().focus().updateAttributes("contentMedia", { alt: alt.trim() }).run();
      },
    },
    { name: "file", icon: "attach_file", label: "editor.file", active: () => false, run: () => choose("") },
  ];
}
