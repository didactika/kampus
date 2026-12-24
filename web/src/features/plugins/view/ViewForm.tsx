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
 * A form of a view. What the person writes goes to the plugin as a value for each field, by its name, and what the
 * plugin finds wrong is told under its field, with what was written still there. No field has a name of its own in the
 * page, so a browser fills none of them with a password it keeps.
 */

import Box from "@mui/material/Box";
import Checkbox from "@mui/material/Checkbox";
import FormControlLabel from "@mui/material/FormControlLabel";
import FormHelperText from "@mui/material/FormHelperText";
import Stack from "@mui/material/Stack";
import { useId, useState, type FormEvent } from "react";

import { Button, MultiSelectField, SelectField, TextField } from "@kampus/ui";
import type { Schema } from "@kampus/sdk";

import { useI18n } from "../../../i18n/I18nProvider";
import { dayInput, momentInput, momentOf } from "../../../i18n/moments";
import { useView, type ViewElement } from "./context";

/** A field of a form. */
type Field = Schema<"ViewField">;

/** What a field holds while it is filled in: the text of its control, whether it is on, or the values chosen. */
type Held = string | boolean | readonly string[];

/** What a field starts with. */
function starting({ input }: Field, timeZone: string): Held {
  switch (input.type) {
    case "number":
      return input.value === null || input.value === undefined ? "" : String(input.value);
    case "day":
      return dayInput(input.value);
    case "moment":
      return momentInput(input.value, timeZone);
    case "switch":
      return input.value ?? false;
    case "several":
      return input.values ?? [];
    default:
      return input.value ?? "";
  }
}

/** What the action receives for a field. */
function sent({ input }: Field, held: Held, timeZone: string): unknown {
  if (typeof held !== "string") return held;
  switch (input.type) {
    case "number":
      return held.trim() === "" ? null : Number(held);
    case "day":
      return held || null;
    case "moment":
      return momentOf(held, timeZone);
    default:
      return held;
  }
}

/** Whether a field that cannot be left empty is. */
const isEmpty = (held: Held) => (typeof held === "string" ? held.trim() === "" : typeof held === "boolean" ? !held : held.length === 0);

/** `<ViewForm element={form} />` */
export function ViewForm({ element }: { readonly element: Extract<ViewElement, { readonly kind: "form" }> }) {
  const { t, timeZone } = useI18n();
  const id = useId();
  const view = useView();
  const [written, setWritten] = useState<Readonly<Record<string, Held>>>({});
  const [missing, setMissing] = useState<ReadonlySet<string>>(new Set());
  const held = (field: Field) => written[field.name] ?? starting(field, timeZone);

  const write = (field: Field) => (value: Held) => {
    setWritten((known) => ({ ...known, [field.name]: value }));
    setMissing((known) => new Set([...known].filter((name) => name !== field.name)));
    view.forget(field.name);
  };

  function send(event: FormEvent) {
    event.preventDefault();
    event.stopPropagation();
    if (view.busy || view.disabled) return;
    const empty = element.fields.filter((field) => field.required && isEmpty(held(field)));
    setMissing(new Set(empty.map((field) => field.name)));
    if (empty.length) return;
    const values = Object.fromEntries(element.fields.map((field) => [field.name, sent(field, held(field), timeZone)]));
    void view.press({ action: element.press.action, input: { values, input: element.press.input ?? null } }, id);
  }

  return (
    <Box component="form" method="post" noValidate autoComplete="off" onSubmit={send}>
      <Stack spacing={2.5}>
        {element.fields.map((field) => (
          <Control
            key={field.name}
            field={field}
            held={held(field)}
            error={missing.has(field.name) ? t("field.rule.required") : view.problems[field.name]}
            disabled={view.disabled}
            onChange={write(field)}
          />
        ))}
        <div>
          <Button type="submit" variant="filled" busy={view.pressed === id} disabled={view.disabled || (view.busy && view.pressed !== id)}>
            {element.submit}
          </Button>
        </div>
      </Stack>
    </Box>
  );
}

/** The props of `Control`. */
interface ControlProps {
  readonly field: Field;
  readonly held: Held;
  readonly error?: string | undefined;
  readonly disabled: boolean;
  readonly onChange: (value: Held) => void;
}

/** The control of a field, from what it takes. */
function Control({ field, held, error, disabled, onChange }: ControlProps) {
  const { t } = useI18n();
  const id = useId();
  const { input, label } = field;
  const common = { label, disabled, ...(field.hint ? { hint: field.hint } : {}), ...(field.required ? { required: true } : {}), ...(error ? { error } : {}) };
  const text = typeof held === "string" ? held : "";
  const typed = { value: text, onChange: (event: { readonly target: { readonly value: string } }) => onChange(event.target.value) };
  switch (input.type) {
    case "line":
      return <TextField {...common} {...typed} width={input.max <= 60 ? "medium" : "long"} inputProps={{ maxLength: input.max }} />;
    case "lines":
      return <TextField {...common} {...typed} multiline minRows={3} maxRows={12} inputProps={{ maxLength: input.max }} />;
    case "number":
      return <TextField {...common} {...typed} type="number" width="number" inputProps={{ min: input.min ?? undefined, max: input.max ?? undefined, step: input.whole ? 1 : "any" }} />;
    case "day":
      return <TextField {...common} {...typed} type="date" width="short" />;
    case "moment":
      return <TextField {...common} {...typed} type="datetime-local" width="medium" />;
    case "one": {
      const options = input.options.map(({ value, text: shown }) => ({ value, label: shown }));
      return <SelectField {...common} width="medium" value={text} onChange={onChange} noMatch={t("plugins.view.nomatch")} options={options.some(({ value }) => value === "") ? options : [{ value: "", label: t("plugins.view.none") }, ...options]} />;
    }
    case "several":
      return <MultiSelectField {...common} width="long" value={Array.isArray(held) ? held : []} onChange={onChange} noMatch={t("plugins.view.nomatch")} options={input.options.map(({ value, text: shown }) => ({ value, label: shown }))} />;
    case "switch": {
      const described = [field.hint ? `${id}-hint` : "", error ? `${id}-error` : ""].filter(Boolean).join(" ") || undefined;
      return (
        <div>
          <FormControlLabel label={label} disabled={disabled} control={<Checkbox checked={held === true} onChange={(event) => onChange(event.target.checked)} slotProps={{ input: { "aria-describedby": described } }} />} />
          {field.hint ? <FormHelperText id={`${id}-hint`}>{field.hint}</FormHelperText> : null}
          {error ? (
            <FormHelperText id={`${id}-error`} error>
              {error}
            </FormHelperText>
          ) : null}
        </div>
      );
    }
  }
}
