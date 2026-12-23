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
 * What an action of a rule needs to be told, a field for each parameter it declares: a number, yes or no, one of a
 * list or a text. A group is chosen by its name, after the course it is in.
 */

import FormControlLabel from "@mui/material/FormControlLabel";
import Switch from "@mui/material/Switch";
import { useState } from "react";

import { SelectField, TextField } from "@kampus/ui";

import type { Schema } from "@kampus/sdk";
import { useI18n } from "../../../i18n/I18nProvider";
import { useCourseSearch } from "../../courses/useCourseSearch";
import { useRead } from "../../shell/useRead";

/** A parameter an action declares. */
export type Parameter = Schema<"RuleActionParameter">;

/** The values of the parameters of an action, by their keys. */
export type Parameters = Readonly<Record<string, unknown>>;

/** The parameter that holds a group of a course. */
const GROUP = "group";

/** Whether every parameter an action asks for has a value. */
export function complete(declared: readonly Parameter[], values: Parameters): boolean {
  return declared.every((parameter) => !parameter.required || (values[parameter.key] !== undefined && values[parameter.key] !== ""));
}

/** A group of a course: the course is searched, then the group is chosen among its own. */
function GroupOfCourse({ campus, value, onChange, error }: { readonly campus: string; readonly value: string; readonly onChange: (group: string) => void; readonly error?: string }) {
  const { t } = useI18n();
  const [course, setCourse] = useState<{ readonly value: string; readonly label: string } | null>(null);
  const { options, onSearch } = useCourseSearch({ campus, chosen: course ? [course.value] : [], known: course ? [course] : [] });
  const { data: groups } = useRead<readonly { readonly id: string; readonly name: string }[]>(course ? `/courses/courses/${course.value}/groups` : null);
  return (
    <>
      <SelectField
        label={t("admin.rules.course")}
        required
        value={course?.value ?? ""}
        options={options}
        onSearch={onSearch}
        searchPlaceholder={t("select.search")}
        noMatch={t("select.nomatch")}
        onChange={(id) => {
          const found = options.find((option) => option.value === id);
          setCourse(found ? { value: found.value, label: found.label } : null);
          onChange("");
        }}
      />
      <SelectField
        label={t("admin.rules.group")}
        required
        disabled={!groups?.length}
        hint={course && groups && !groups.length ? t("admin.rules.group.none") : undefined}
        error={error}
        value={value}
        options={[{ value: "", label: t("conditions.choose"), disabled: true }, ...(groups ?? []).map((group) => ({ value: group.id, label: group.name }))]}
        onChange={onChange}
      />
    </>
  );
}

/** The props of `RuleParameters`. */
export interface RuleParametersProps {
  readonly campus: string;
  /** The code of the action, which names its parameters in the strings of its module. */
  readonly action: string;
  readonly declared: readonly Parameter[];
  readonly values: Parameters;
  /** What is wrong with a parameter, by its key. */
  readonly problem: (key: string) => string | undefined;
  readonly onChange: (values: Parameters) => void;
}

/** `<RuleParameters campus={campus} action={code} declared={params} values={values} problem={why} onChange={set} />` */
export function RuleParameters({ campus, action, declared, values, problem, onChange }: RuleParametersProps) {
  const { or } = useI18n();
  return declared.map(({ key, kind, required }) => {
    const set = (value: unknown) => onChange({ ...values, [key]: value });
    const value = values[key];
    const label = or(`${action}.${key}`, key);
    if (key === GROUP) return <GroupOfCourse key={key} campus={campus} value={String(value ?? "")} error={problem(key)} onChange={set} />;
    switch (kind.type) {
      case "boolean":
        return <FormControlLabel key={key} control={<Switch checked={value === true} onChange={(event) => set(event.target.checked)} />} label={label} />;
      case "integer":
        return <TextField key={key} label={label} type="number" width="number" required={required} value={value === undefined ? "" : String(value)} error={problem(key)} onChange={(event) => set(event.target.value === "" ? undefined : Number(event.target.value))} />;
      case "choice":
        return <SelectField key={key} label={label} required={required} value={String(value ?? "")} error={problem(key)} onChange={set} options={kind.options.map((option) => ({ value: option, label: or(`${action}.${key}.${option}`, option) }))} />;
      default:
        return <TextField key={key} label={label} required={required} value={String(value ?? "")} error={problem(key)} onChange={(event) => set(event.target.value)} />;
    }
  });
}
