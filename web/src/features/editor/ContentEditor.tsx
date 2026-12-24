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
 * The editor of the text of a teacher: that of rich text with headings, tables, pictures and files, which are chosen,
 * dropped or pasted, and sent at once. What the text keeps is the file and not its address.
 */

import LinearProgress from "@mui/material/LinearProgress";
import Typography from "@mui/material/Typography";
import type { Editor } from "@tiptap/react";
import { useMemo, useRef, useState } from "react";

import { explain } from "../../api/explain";
import { useI18n } from "../../i18n/I18nProvider";
import { uploadFile, uploadWords } from "../files/upload";
import { asKept } from "./content-format";
import { CONTENT_EXTENSIONS, contentButtons, insertFile } from "./content-tools";
import type { Ask } from "./registry";
import { CONTENT_LOOK } from "./RichText";
import { RichTextEditor, type RichTextEditorProps } from "./RichTextEditor";

/** The files inside the texts of activities. */
const AREA = "activities.content";

/** The props of `ContentEditor`. */
export interface ContentEditorProps extends Omit<RichTextEditorProps, "kit" | "children" | "bare"> {
  /** The scope of the activity the text is of, for its files. */
  readonly scope: string;
}

/** `<ContentEditor value={html} onChange={setHtml} label="Text" scope={module.scope} />` */
export function ContentEditor({ scope, ...rest }: ContentEditorProps) {
  const { t, language } = useI18n();
  const input = useRef<HTMLInputElement>(null);
  const place = useRef<{ readonly editor: Editor; readonly ask: Ask } | null>(null);
  const [sending, setSending] = useState<{ readonly name: string; readonly share: number } | null>(null);
  const [problem, setProblem] = useState<string | null>(null);

  const add = async (editor: Editor, files: readonly File[]) => {
    setProblem(null);
    for (const file of files) {
      try {
        setSending({ name: file.name, share: 0 });
        const sent = await uploadFile(file, { area: AREA, scope }, (share) => setSending({ name: file.name, share })).done;
        const picture = sent.media_type.startsWith("image/");
        // A picture asks at once what it shows, for whoever does not see it; it may be said later.
        const alt = picture ? await place.current?.ask("editor.picture.alt") : null;
        insertFile(editor, sent, alt?.trim() ?? "");
      } catch (failure) {
        setProblem(explain(t, failure, uploadWords(t, language, failure), t("files.failed")) ?? t("files.failed"));
      }
    }
    setSending(null);
  };
  const latest = useRef(add);
  latest.current = add;

  const kit = useMemo(
    () => ({
      extensions: CONTENT_EXTENSIONS,
      buttons: contentButtons((accept) => {
        if (!input.current) return;
        input.current.accept = accept;
        input.current.click();
      }),
      look: CONTENT_LOOK,
      asKept,
      onFiles: (editor: Editor, files: readonly File[]) => void latest.current(editor, files),
      ready: (editor: Editor, ask: Ask) => {
        place.current = { editor, ask };
      },
    }),
    [],
  );
  return (
    <RichTextEditor {...rest} kit={kit}>
      <input
        ref={input}
        hidden
        type="file"
        multiple
        aria-label={t("editor.file")}
        onChange={(event) => {
          const files = [...(event.target.files ?? [])];
          event.target.value = "";
          if (place.current) void add(place.current.editor, files);
        }}
      />
      {sending ? <LinearProgress variant="determinate" value={sending.share * 100} aria-label={t("files.sending", { name: sending.name })} /> : null}
      {problem ? (
        <Typography variant="caption" color="error" role="alert" sx={{ display: "block", px: 1.5, pt: 1 }}>
          {problem}
        </Typography>
      ) : null}
    </RichTextEditor>
  );
}
