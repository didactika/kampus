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
 * A field for a day and time: it shows a moment in the time zone of the person and gives it as the API keeps it, or none
 * while it is empty.
 */

import { TextField, type TextFieldProps } from "@kampus/ui";

import { useI18n } from "../../i18n/I18nProvider";
import { momentInput, momentOf } from "../../i18n/moments";

/** The props of `MomentField`. */
export interface MomentFieldProps extends Omit<TextFieldProps, "value" | "onChange" | "type"> {
  /** The moment, as the API gives it. */
  readonly value: string | null | undefined;
  readonly onChange: (value: string | null) => void;
}

/** `<MomentField label="Due" value="2030-01-15T09:00:00Z" onChange={setDue} />` */
export function MomentField({ value, onChange, ...field }: MomentFieldProps) {
  const { timeZone } = useI18n();
  return <TextField width="medium" {...field} type="datetime-local" value={momentInput(value, timeZone)} onChange={(event) => onChange(momentOf(event.target.value, timeZone))} />;
}
