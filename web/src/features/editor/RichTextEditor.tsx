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
 * The rich editor of Kampus, on Tiptap: the formats of user content (bold, italic, underline, strike, lists, quotes,
 * links) and whatever the modules and plugins of the build register. It writes HTML in the format the server keeps and
 * sanitises, so what it shows is what will be stored. Bare, it is part of the page it edits: no border, and its
 * toolbar shows only while it has the focus.
 */

import Box from "@mui/material/Box";
import IconButton from "@mui/material/IconButton";
import Menu from "@mui/material/Menu";
import MenuItem from "@mui/material/MenuItem";
import Popover from "@mui/material/Popover";
import Stack from "@mui/material/Stack";
import Tooltip from "@mui/material/Tooltip";
import { EditorContent, useEditor, useEditorState, type AnyExtension, type Editor } from "@tiptap/react";
import StarterKit from "@tiptap/starter-kit";
import { useEffect, useRef, useState, type ReactNode } from "react";

import { Button, Icon, TextField } from "@kampus/ui";

import { useI18n } from "../../i18n/I18nProvider";
import { RICH_TEXT_LOOK } from "./RichText";
import { CORE_BUTTONS, editorExtensions, type Ask, type EditorButton, type Pick } from "./registry";

/** What an editor of a format wider than that of rich text brings. */
export interface EditorKit {
  /** The extensions of its format, instead of those of rich text. */
  readonly extensions: readonly AnyExtension[];
  /** Its buttons, after those of rich text. */
  readonly buttons: readonly EditorButton[];
  /** Its look, over that of rich text. */
  readonly look: Readonly<Record<string, object>>;
  /** Its HTML as it is kept, from that of the editor. */
  readonly asKept: (html: string) => string;
  /** Takes the files dropped on the text or pasted into it. */
  readonly onFiles: (editor: Editor, files: readonly File[]) => void;
  /** Its editor and how it asks for a text, once it is drawn, for what the kit does on its own. */
  readonly ready: (editor: Editor, ask: Ask) => void;
}

/** The props of `RichTextEditor`. */
export interface RichTextEditorProps {
  /** The HTML it starts with; another value replaces what it shows. */
  readonly value: string;
  /** Called with the HTML as it changes; empty when nothing is written. */
  readonly onChange: (html: string) => void;
  /** What it says while empty, already in the language of the page. */
  readonly placeholder?: string;
  /** Its name, for assistive technology. */
  readonly label: string;
  /** Whether it shows as part of the page it edits, without a border. */
  readonly bare?: boolean;
  /** What it brings for a wider format, such as that of the text of a teacher. */
  readonly kit?: EditorKit;
  /** What it says under the toolbar, such as how a file is being sent. */
  readonly children?: ReactNode;
}

/** A question the editor asks, such as the address of a link. */
interface Question {
  readonly label: string;
  readonly text: string;
  readonly done: (text: string | null) => void;
}

/** Some things to choose among, by the keys of their labels. */
interface Choice {
  readonly labels: readonly string[];
  readonly done: (one: string | null) => void;
}

/** The formats of user content: no headings, rules or images, which the server would remove. */
const FORMATS: readonly AnyExtension[] = [StarterKit.configure({ heading: false, horizontalRule: false, link: { openOnClick: false, autolink: true } })];

/**
 * What the editor needs to write in place, which its library would add in a style of its own that the policy of the
 * page refuses: spaces kept as they are typed, and the cursor drawn where no text can take it.
 */
const WRITING_LOOK = {
  position: "relative",
  overflowWrap: "break-word",
  whiteSpace: "break-spaces",
  fontVariantLigatures: "none",
  "& [contenteditable=false]": { whiteSpace: "normal" },
  "& img.ProseMirror-separator": { display: "inline", border: 0, m: 0, inlineSize: 0, blockSize: 0 },
  "& .ProseMirror-gapcursor": { display: "none", pointerEvents: "none", position: "absolute", m: 0 },
  "& .ProseMirror-gapcursor::after": { content: '""', display: "block", inlineSize: 20, borderBlockStart: 1, borderColor: "text.primary" },
  "&.ProseMirror-focused .ProseMirror-gapcursor": { display: "block" },
} as const;

/** `<RichTextEditor value={html} onChange={setHtml} label="Text" />` */
export function RichTextEditor({ value, onChange, placeholder, label, bare = false, kit, children }: RichTextEditorProps) {
  const { t } = useI18n();
  const extensions = editorExtensions();
  const buttons = [...CORE_BUTTONS, ...(kit?.buttons ?? []), ...extensions.flatMap((e) => e.buttons ?? [])];
  const latest = useRef(kit);
  latest.current = kit;
  const own = useRef<Editor | null>(null);
  /** Gives the kit the files of a paste or a drop; the editor does the rest when there are none. */
  const taken = (files: FileList | undefined | null) => {
    if (!latest.current || !own.current || !files?.length) return false;
    latest.current.onFiles(own.current, [...files]);
    return true;
  };
  /** The text as it is kept; empty when nothing is written. */
  const written = (e: Editor) => (e.isEmpty ? "" : (latest.current?.asKept(e.getHTML()) ?? e.getHTML()));
  const editor = useEditor({
    immediatelyRender: false,
    injectCSS: false,
    extensions: [...(kit?.extensions ?? FORMATS), ...extensions.flatMap((e) => e.extensions ?? [])],
    content: value,
    editorProps: {
      attributes: { "aria-label": label, "aria-multiline": "true", role: "textbox", ...(placeholder ? { "aria-placeholder": placeholder } : {}) },
      handlePaste: (_, event) => taken(event.clipboardData?.files),
      handleDrop: (_, event, __, moved) => !moved && taken(event.dataTransfer?.files),
    },
    onUpdate: ({ editor: e }) => onChange(written(e)),
  });
  // A value given from outside, such as another language, replaces what the editor shows.
  useEffect(() => {
    if (editor && value !== written(editor)) editor.commands.setContent(value, { emitUpdate: false });
  }, [editor, value]);
  const active = useEditorState({
    editor,
    selector: ({ editor: e }) => Object.fromEntries(buttons.map((b) => [b.name, e ? b.active(e) : false])),
  });
  const empty = useEditorState({ editor, selector: ({ editor: e }) => (e ? e.isEmpty : value === "") });
  const toolbar = useRef<HTMLDivElement>(null);
  const [question, setQuestion] = useState<Question | null>(null);
  const ask: Ask = (key, initial = "") => new Promise((done) => setQuestion({ label: t(key), text: initial, done }));
  const answer = (text: string | null) => {
    question?.done(text);
    setQuestion(null);
  };
  const [choice, setChoice] = useState<Choice | null>(null);
  const pick: Pick = (labels) => new Promise((done) => setChoice({ labels, done }));
  const chosen = (one: string | null) => {
    choice?.done(one);
    setChoice(null);
  };
  useEffect(() => {
    own.current = editor;
    if (editor) latest.current?.ready(editor, ask);
  }, [editor]);
  return (
    <Box
      data-empty={empty ?? true}
      sx={{
        position: "relative",
        borderRadius: "var(--k-shape-large)",
        border: bare ? 0 : 1,
        borderColor: "divider",
        bgcolor: bare ? "transparent" : "background.paper",
        "&:focus-within": bare ? {} : { borderColor: "primary.main" },
        "& .tiptap": { outline: "none", minBlockSize: bare ? 24 : 120, px: bare ? 0 : 1.5, py: bare ? 0 : 1, ...WRITING_LOOK, ...RICH_TEXT_LOOK, ...kit?.look },
        // What it says while empty is drawn over its first line, which the text then takes.
        "&[data-empty=true] .tiptap > p:only-child::before": {
          content: JSON.stringify(placeholder ?? ""),
          color: "text.disabled",
          float: "inline-start",
          blockSize: 0,
          pointerEvents: "none",
        },
        ...(bare ? { "& .editor-toolbar": { display: "none" }, "&:focus-within .editor-toolbar": { display: "flex" } } : {}),
      }}
    >
      <Stack
        ref={toolbar}
        className="editor-toolbar"
        direction="row"
        role="toolbar"
        aria-label={t("editor.toolbar")}
        sx={{
          flexWrap: "wrap",
          gap: 0.25,
          p: 0.5,
          ...(bare
            ? { position: "absolute", insetBlockEnd: "100%", insetInlineStart: 0, mb: 0.5, zIndex: 3, borderRadius: "var(--k-shape-full)", bgcolor: "background.paper", border: 1, borderColor: "divider", boxShadow: 3 }
            : { position: "sticky", insetBlockStart: 0, zIndex: 2, borderBottom: 1, borderColor: "divider", bgcolor: "background.paper", borderStartStartRadius: "inherit", borderStartEndRadius: "inherit" }),
        }}
      >
        {buttons.map((button) => (
          <Tooltip key={button.name} title={t(button.label)}>
            <IconButton
              size="small"
              aria-label={t(button.label)}
              aria-pressed={Boolean(active?.[button.name])}
              color={active?.[button.name] ? "primary" : "default"}
              onMouseDown={(event) => event.preventDefault()}
              onClick={() => {
                if (editor) void button.run(editor, ask, pick);
              }}
            >
              <Icon name={button.icon} size="small" />
            </IconButton>
          </Tooltip>
        ))}
      </Stack>
      {children}
      <EditorContent editor={editor} />
      <Menu open={choice !== null} anchorEl={toolbar.current} onClose={() => chosen(null)} anchorOrigin={{ vertical: "bottom", horizontal: "left" }}>
        {(choice?.labels ?? []).map((one) => (
          <MenuItem key={one} onClick={() => chosen(one)}>
            {t(one)}
          </MenuItem>
        ))}
      </Menu>
      <Popover open={question !== null} anchorEl={toolbar.current} onClose={() => answer(null)} anchorOrigin={{ vertical: "bottom", horizontal: "left" }}>
        <Box
          component="form"
          sx={{ p: 2, display: "flex", gap: 1, alignItems: "flex-end", minInlineSize: 320 }}
          onSubmit={(event) => {
            event.preventDefault();
            // The question is drawn over the page and still belongs to the form the editor is in, which is not sent.
            event.stopPropagation();
            answer(question?.text ?? null);
          }}
        >
          <TextField
            autoFocus
            label={question?.label ?? ""}
            value={question?.text ?? ""}
            onChange={(event) => setQuestion((q) => (q ? { ...q, text: event.target.value } : q))}
            sx={{ flex: 1 }}
          />
          <Button variant="filled" type="submit">
            {t("dashboard.apply")}
          </Button>
        </Box>
      </Popover>
    </Box>
  );
}
