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
// @package   web/ui
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

"use client";

/**
 * A text field with its label above it, as Didactika's forms have it, so the label is always read and never covers
 * the value. Its hint and its error sit under it and are tied to the field; an error from the server is shown until
 * the person types. It is a real input, so it takes part in the form around it, and what is written in it before the
 * page is alive is not lost.
 */

import FormControl from "@mui/material/FormControl";
import FormHelperText from "@mui/material/FormHelperText";
import FormLabel from "@mui/material/FormLabel";
import OutlinedInput, { type OutlinedInputProps } from "@mui/material/OutlinedInput";
import { useForkRef } from "@mui/material/utils";
import { useId, useRef } from "react";

import { useEarlyText, type Written } from "./useEarlyText";

/**
 * How wide a field is, from what it holds: a number, a short value (a code, a date), a medium one (a name, an email, a
 * choice), a long one (a sentence, an address), or the whole width (a text). A field is never wider than its content
 * needs, so forms read in one glance.
 */
export type FieldWidth = "number" | "short" | "medium" | "long" | "full";

/** The largest inline size of each width. */
export const FIELD_WIDTHS: Readonly<Record<FieldWidth, string>> = {
  number: "11rem",
  short: "15rem",
  medium: "22rem",
  long: "36rem",
  full: "100%",
};

/** The props of `TextField`. */
export interface TextFieldProps extends Omit<OutlinedInputProps, "error" | "label"> {
  /** The visible label; every field has one. */
  readonly label: string;
  /** Help under the field. */
  readonly hint?: string;
  /** An error to show, such as one the server returned. */
  readonly error?: string;
  /** How wide it is, from what it holds; the whole width when not given. */
  readonly width?: FieldWidth;
}

/** `<TextField label="Email" name="email" type="email" required />` */
export function TextField({ label, hint, error, id, required, disabled, fullWidth = true, width = "full", ...input }: TextFieldProps) {
  const own = useId();
  const written = useRef<Written>(null);
  const node = useForkRef(written, input.inputRef);
  useEarlyText(written, input.value, input.onChange);
  const field = id ?? own;
  const described = [hint ? `${field}-hint` : "", error ? `${field}-error` : ""].filter(Boolean).join(" ") || undefined;
  return (
    <FormControl fullWidth={fullWidth} required={required} disabled={disabled} error={Boolean(error)} sx={{ maxInlineSize: FIELD_WIDTHS[width] }}>
      <FormLabel htmlFor={field}>{label}</FormLabel>
      <OutlinedInput
        id={field}
        required={required}
        {...input}
        inputRef={node}
        inputProps={{ ...input.inputProps, "aria-describedby": described, "aria-invalid": error ? true : undefined }}
      />
      {hint ? <FormHelperText id={`${field}-hint`} error={false}>{hint}</FormHelperText> : null}
      {error ? <FormHelperText id={`${field}-error`}>{error}</FormHelperText> : null}
    </FormControl>
  );
}
