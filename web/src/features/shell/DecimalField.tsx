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
 * A field for a number with decimals, such as a grade: it shows it with the decimal mark of the language, takes a comma or
 * a point, and gives it as the API writes it. A field of the kind `number` follows the language of the browser instead, and
 * says nothing of what it does not understand.
 */

import { type ChangeEvent, useState } from "react";

import { TextField, type TextFieldProps } from "@kampus/ui";

import { decimalOf, isDecimal } from "../../i18n/decimals";
import { useI18n } from "../../i18n/I18nProvider";

/** What an input needs to hold a number with decimals. */
export interface DecimalInput {
  readonly value: string;
  readonly onChange: (event: ChangeEvent<HTMLInputElement | HTMLTextAreaElement>) => void;
}

/** `const input = useDecimal("7.5", (value) => …)`: what the person writes stays as they write it while it is that number. */
export function useDecimal(value: string | number | null | undefined, onChange: (value: string) => void): DecimalInput {
  const { typed } = useI18n();
  const [text, setText] = useState("");
  return {
    value: isDecimal(text, value) ? text : typed(value ?? ""),
    onChange: (event) => {
      setText(event.target.value);
      onChange(decimalOf(event.target.value));
    },
  };
}

/** The props of `DecimalField`. */
export interface DecimalFieldProps extends Omit<TextFieldProps, "value" | "onChange" | "type"> {
  /** The number as the API writes it, empty when there is none. */
  readonly value: string | number | null | undefined;
  /** What the person wrote, as the API writes a number when it is one. */
  readonly onChange: (value: string) => void;
}

/** `<DecimalField label="Grade" value="7.5" onChange={setGrade} />` */
export function DecimalField({ value, onChange, inputProps, ...field }: DecimalFieldProps) {
  const input = useDecimal(value, onChange);
  return <TextField width="number" autoComplete="off" {...field} {...input} inputProps={{ inputMode: "decimal", ...inputProps }} />;
}
