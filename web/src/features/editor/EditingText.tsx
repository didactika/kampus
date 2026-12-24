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

/** The fields of the texts of a widget while its page is arranged, loaded only then: a page that is read has none. */

import Box from "@mui/material/Box";
import InputBase from "@mui/material/InputBase";
import Typography from "@mui/material/Typography";
import { useState, type SyntheticEvent } from "react";

import { useI18n } from "../../i18n/I18nProvider";
import type { EditableRichTextProps, EditableTextProps, EditInPlaceValue } from "./EditInPlace";
import { LanguagePicker, filledIn } from "./LanguagePicker";
import { RichTextEditor } from "./LazyRichTextEditor";
import { textIn, translated, withText } from "./translated";

/** The language every text starts in when it has none of its own. */
const FALLBACK = "en";

/** Keeps a press or a key inside a field from moving or selecting the widget around it. */
const contained = {
  onPointerDown: (event: SyntheticEvent) => event.stopPropagation(),
  onKeyDown: (event: SyntheticEvent) => event.stopPropagation(),
};

/** What every text being written needs: its value now, the language being written, and how to write it. */
function useWriting(edit: EditInPlaceValue, setting: string, given: unknown) {
  const { language, languages } = useI18n();
  const [writing, setWriting] = useState(language);
  const declared = edit.declared.find((d) => d.key === setting);
  const value = edit.settings[setting] ?? given;
  const translatable = Boolean(declared?.translatable) && languages.length > 1;
  return {
    value,
    writing,
    setWriting,
    translatable,
    required: Boolean(declared?.required),
    name: edit.nameOf(setting),
    // A language with no text of its own starts from the text it reads now; it keeps its own once it is written.
    current: (translatable ? textIn(value, writing, FALLBACK) : "") || translated(value, writing),
    write: (text: string) => edit.set(setting, translatable ? withText(value, writing, text, FALLBACK) : text),
  };
}

/** The language a text is written in, floating over it while it is edited. */
function Languages({ value, writing, onWrite }: { readonly value: unknown; readonly writing: string; readonly onWrite: (language: string) => void }) {
  const { languages } = useI18n();
  const [open, setOpen] = useState(false);
  return (
    <Box className="edit-languages" data-open={open} sx={{ position: "absolute", insetBlockEnd: "100%", insetInlineEnd: 0, mb: 0.5, zIndex: 3 }}>
      <LanguagePicker compact languages={languages} value={writing} onChange={onWrite} filled={filledIn(value)} onOpen={setOpen} />
    </Box>
  );
}

/** The look of a text that can be edited: marked on hover, outlined while it has the focus, red when it may not be empty. */
const editable = (wrong: boolean) => ({
  position: "relative",
  pointerEvents: "auto",
  cursor: "text",
  borderRadius: "var(--k-shape-small)",
  outline: "1px dashed transparent",
  outlineOffset: 4,
  transition: "outline-color 120ms",
  "&:hover": { outlineColor: "currentColor" },
  "&:focus-within": { outline: "2px solid", outlineColor: wrong ? "error.main" : "currentColor" },
  "& .edit-languages": { display: "none" },
  "&:focus-within .edit-languages, & .edit-languages[data-open=true]": { display: "flex" },
}) as const;

/** What says that a text may not be empty. */
function Required() {
  const { t } = useI18n();
  return (
    <Box component="span" role="alert" sx={{ display: "block", typography: "caption", color: "error.main" }}>
      {t("setting.error.required")}
    </Box>
  );
}

/** The field of a text, in its place and its typography. */
export function EditingText({ edit, setting, value: given, fallback = "", placeholder, variant, id, sx }: EditableTextProps & { readonly edit: EditInPlaceValue }) {
  const { t } = useI18n();
  const { value, writing, setWriting, translatable, required, name, current, write } = useWriting(edit, setting, given);
  const [wrong, setWrong] = useState(false);
  return (
    <Typography variant={variant} component="div" id={id} className="editable-text" sx={[editable(wrong), ...(Array.isArray(sx) ? sx : [sx])]} {...contained}>
      {translatable ? <Languages value={value} writing={writing} onWrite={setWriting} /> : null}
      <InputBase
        fullWidth
        multiline
        value={current}
        placeholder={placeholder ?? fallback}
        inputProps={{ "aria-label": t("editor.text", { setting: name }), "aria-invalid": wrong }}
        onChange={(event) => {
          const text = event.target.value.replace(/\n/g, " ");
          // A text that may not be empty keeps its last value until something is written.
          const empty = !text.trim();
          setWrong(required && empty);
          if (!(required && empty)) write(text);
        }}
        sx={{
          font: "inherit",
          color: "inherit",
          letterSpacing: "inherit",
          p: 0,
          // What readers see while it is empty reads as any other text; only what they never see is dimmed.
          "& textarea": { font: "inherit", lineHeight: "inherit", p: 0, "&::placeholder": { color: "inherit", opacity: placeholder ? 0.6 : 1 } },
        }}
      />
      {wrong ? <Required /> : null}
    </Typography>
  );
}

/** The editor of a rich text, in its place. */
export function EditingRichText({ edit, setting, value: given, placeholder = "" }: EditableRichTextProps & { readonly edit: EditInPlaceValue }) {
  const { t } = useI18n();
  const { value, writing, setWriting, translatable, required, name, current, write } = useWriting(edit, setting, given);
  const [wrong, setWrong] = useState(false);
  return (
    <Box className="editable-text" sx={editable(wrong)} {...contained}>
      {translatable ? <Languages value={value} writing={writing} onWrite={setWriting} /> : null}
      <RichTextEditor
        bare
        label={t("editor.text", { setting: name })}
        value={current}
        placeholder={placeholder || t("editor.write")}
        onChange={(html) => {
          setWrong(required && !html);
          if (!(required && !html)) write(html);
        }}
      />
      {wrong ? <Required /> : null}
    </Box>
  );
}
