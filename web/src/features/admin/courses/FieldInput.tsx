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

/** The field of the value of a custom field of a record, from its type: a text, a number, a date, yes or no, choices or a person. */

import FormControlLabel from "@mui/material/FormControlLabel";
import Switch from "@mui/material/Switch";
import { useEffect, useState } from "react";

import { MultiSelectField, SelectField, TextField } from "@kampus/ui";

import { browserApi } from "../../../api/browser";
import type { Me } from "../../../api/types";
import { useI18n } from "../../../i18n/I18nProvider";
import { AccountPicker } from "../roles/AccountPicker";

/** A custom field as a record reads it. */
export interface FieldOfRecord {
  readonly code: string;
  readonly name: string;
  readonly type: "text" | "integer" | "date" | "boolean" | "choice" | "choices" | "account";
  readonly required: boolean;
  readonly max_length?: number | null;
  readonly choices: readonly { readonly code: string; readonly label: string }[];
}

/** The person a field of a person holds, read once. */
function PersonField({ campus, field, value, onChange }: { readonly campus: string; readonly field: FieldOfRecord; readonly value: unknown; readonly onChange: (value: unknown) => void }) {
  const [person, setPerson] = useState<Me | null>(null);
  useEffect(() => {
    if (typeof value !== "string" || person?.id === value) return undefined;
    let current = true;
    browserApi<Me>(`/identity/accounts/${value}`)
      .then((found) => current && setPerson(found))
      .catch(() => current && setPerson(null));
    return () => {
      current = false;
    };
  }, [value, person]);
  return (
    <AccountPicker
      campus={campus}
      value={typeof value === "string" ? person : null}
      onChange={(chosen) => {
        setPerson(chosen);
        onChange(chosen?.id ?? null);
      }}
      label={field.name}
    />
  );
}

/** `<FieldInput campus={campus} field={field} value={value} onChange={set} />` */
export function FieldInput({ campus, field, value, onChange }: { readonly campus: string; readonly field: FieldOfRecord; readonly value: unknown; readonly onChange: (value: unknown) => void }) {
  const { t } = useI18n();
  switch (field.type) {
    case "boolean":
      return <FormControlLabel control={<Switch checked={value === true} onChange={(event) => onChange(event.target.checked)} />} label={field.name} />;
    case "integer":
      return <TextField label={field.name} required={field.required} type="number" width="number" value={typeof value === "number" ? String(value) : ""} onChange={(event) => onChange(event.target.value === "" ? null : Number(event.target.value))} />;
    case "date":
      return <TextField label={field.name} required={field.required} type="date" width="short" value={typeof value === "string" ? value.slice(0, 10) : ""} onChange={(event) => onChange(event.target.value || null)} />;
    case "choice":
      return (
        <SelectField
          label={field.name}
          required={field.required}
          width="medium"
          value={typeof value === "string" ? value : ""}
          onChange={(code) => onChange(code || null)}
          options={[...(field.required ? [] : [{ value: "", label: t("admin.fields.value.none") }]), ...field.choices.map((c) => ({ value: c.code, label: c.label }))]}
        />
      );
    case "choices":
      return <MultiSelectField label={field.name} required={field.required} value={Array.isArray(value) ? (value as string[]) : []} onChange={(codes) => onChange(codes.length ? codes : null)} options={field.choices.map((c) => ({ value: c.code, label: c.label }))} noMatch={t("admin.fields.value.nomatch")} />;
    case "account":
      return <PersonField campus={campus} field={field} value={value} onChange={onChange} />;
    default:
      return <TextField label={field.name} required={field.required} width="long" value={typeof value === "string" ? value : ""} inputProps={{ maxLength: field.max_length ?? undefined }} onChange={(event) => onChange(event.target.value === "" ? null : event.target.value)} />;
  }
}
