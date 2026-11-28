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
 * Who may open a course module: always, or when all or any of a list of conditions hold (dates, a group, a field of
 * the profile, another course module, a grade), each of which may be turned around; and whether those who may not
 * still see it listed. A tree too deep for a list is kept as it is, and may be started again.
 */

import FormControlLabel from "@mui/material/FormControlLabel";
import IconButton from "@mui/material/IconButton";
import Radio from "@mui/material/Radio";
import RadioGroup from "@mui/material/RadioGroup";
import Stack from "@mui/material/Stack";
import Switch from "@mui/material/Switch";
import Tooltip from "@mui/material/Tooltip";
import Typography from "@mui/material/Typography";
import Alert from "@mui/material/Alert";

import { Button, Icon, SelectField, TextField } from "@kampus/ui";

import { useI18n } from "../../../i18n/I18nProvider";
import { type Condition, KINDS, type Kind, type Listed, PROFILE_FIELDS, PROFILE_OPERATORS, STATES, blank } from "./conditions";

/** What a condition may refer to, in the course. */
export interface Referable {
  readonly modules: readonly { readonly id: string; readonly title: string }[];
  readonly groups: readonly { readonly id: string; readonly name: string }[];
  readonly records: readonly { readonly id: string; readonly title: string }[];
}

/** The value of a moment as a field of a date and a time takes it. */
const local = (value: unknown) => (typeof value === "string" && value ? value.slice(0, 16) : "");

/** A moment of a field of a date and a time, as the API takes it. */
const instant = (value: string) => (value ? new Date(value).toISOString() : null);

/** The fields of the parameters of one condition. */
function Params({ condition, refer, onChange }: { readonly condition: Condition; readonly refer: Referable; readonly onChange: (params: Record<string, unknown>) => void }) {
  const { t } = useI18n();
  const p = condition.params;
  const set = (key: string, value: unknown) => onChange({ ...p, [key]: value });
  switch (condition.kind) {
    case "activities.date":
      return (
        <Stack direction={{ xs: "column", sm: "row" }} spacing={1.5}>
          <TextField label={t("conditions.date.from")} type="datetime-local" width="medium" value={local(p["opens_at"])} onChange={(e) => set("opens_at", instant(e.target.value))} />
          <TextField label={t("conditions.date.until")} type="datetime-local" width="medium" value={local(p["closes_at"])} onChange={(e) => set("closes_at", instant(e.target.value))} />
        </Stack>
      );
    case "activities.group":
      return <SelectField label={t("conditions.group")} width="medium" value={String(p["group"] ?? "")} onChange={(group) => set("group", group)} options={[{ value: "", label: t("conditions.choose"), disabled: true }, ...refer.groups.map((g) => ({ value: g.id, label: g.name }))]} />;
    case "activities.profile":
      return (
        <Stack direction={{ xs: "column", sm: "row" }} spacing={1.5}>
          <SelectField label={t("conditions.profile.field")} width="medium" value={String(p["field"] ?? "given_name")} onChange={(field) => set("field", field)} options={PROFILE_FIELDS.map((f) => ({ value: f, label: t(`conditions.profile.field.${f}`) }))} />
          <SelectField label={t("conditions.profile.operator")} width="medium" value={String(p["operator"] ?? "is")} onChange={(operator) => set("operator", operator)} options={PROFILE_OPERATORS.map((o) => ({ value: o, label: t(`conditions.profile.operator.${o}`) }))} />
          {p["operator"] === "empty" || p["operator"] === "not_empty" ? null : <TextField label={t("conditions.profile.value")} width="medium" value={String(p["value"] ?? "")} onChange={(e) => set("value", e.target.value)} />}
        </Stack>
      );
    case "progress.state":
      return (
        <Stack direction={{ xs: "column", sm: "row" }} spacing={1.5}>
          <SelectField label={t("conditions.state.module")} width="long" value={String(p["module"] ?? "")} onChange={(module) => set("module", module)} options={[{ value: "", label: t("conditions.choose"), disabled: true }, ...refer.modules.map((m) => ({ value: m.id, label: m.title }))]} />
          <SelectField label={t("conditions.state.state")} width="medium" value={String(p["state"] ?? "done")} onChange={(state) => set("state", state)} options={STATES.map((s) => ({ value: s, label: t(`conditions.state.${s}`) }))} />
        </Stack>
      );
    default:
      return (
        <Stack direction={{ xs: "column", sm: "row" }} spacing={1.5}>
          <SelectField label={t("conditions.grade.record")} width="long" value={String(p["record"] ?? "")} onChange={(record) => set("record", record)} options={[{ value: "", label: t("conditions.choose"), disabled: true }, ...refer.records.map((r) => ({ value: r.id, label: r.title }))]} />
          <TextField label={t("conditions.grade.min")} type="number" width="number" value={p["min"] === undefined || p["min"] === null ? "" : String(p["min"])} onChange={(e) => set("min", e.target.value === "" ? null : Number(e.target.value))} />
          <TextField label={t("conditions.grade.max")} type="number" width="number" value={p["max"] === undefined || p["max"] === null ? "" : String(p["max"])} onChange={(e) => set("max", e.target.value === "" ? null : Number(e.target.value))} />
        </Stack>
      );
  }
}

/** The props of `ConditionsEditor`. */
export interface ConditionsEditorProps {
  /** The conditions as a list, or null for a tree too deep to show as one. */
  readonly listed: Listed | null;
  readonly shown: boolean;
  readonly refer: Referable;
  readonly onChange: (listed: Listed) => void;
  readonly onShown: (shown: boolean) => void;
}

/** `<ConditionsEditor listed={listed} shown={shown} refer={refer} onChange={set} onShown={setShown} />` */
export function ConditionsEditor({ listed, shown, refer, onChange, onShown }: ConditionsEditorProps) {
  const { t } = useI18n();
  if (listed === null) {
    return (
      <Alert
        severity="info"
        action={
          <Button variant="text" size="small" onClick={() => onChange({ combine: "all", conditions: [] })}>
            {t("conditions.restart")}
          </Button>
        }
      >
        {t("conditions.deep")}
      </Alert>
    );
  }
  const mode = listed.conditions.length ? listed.combine : "always";
  const change = (key: number, next: Partial<Condition>) => onChange({ ...listed, conditions: listed.conditions.map((c) => (c.key === key ? { ...c, ...next } : c)) });
  return (
    <Stack spacing={2}>
      <RadioGroup
        value={mode}
        aria-label={t("conditions.who")}
        onChange={(event) => {
          const value = event.target.value;
          if (value === "always") onChange({ combine: "all", conditions: [] });
          else onChange({ combine: value as "all" | "any", conditions: listed.conditions.length ? listed.conditions : [blank("activities.date")] });
        }}
      >
        <FormControlLabel value="always" control={<Radio />} label={t("conditions.always")} />
        <FormControlLabel value="all" control={<Radio />} label={t("conditions.all")} />
        <FormControlLabel value="any" control={<Radio />} label={t("conditions.any")} />
      </RadioGroup>
      {listed.conditions.map((condition, index) => (
        <Stack key={condition.key} spacing={1.5} sx={{ p: 2, border: 1, borderColor: "divider", borderRadius: 3 }}>
          <Stack direction="row" spacing={1.5} sx={{ alignItems: "flex-end", flexWrap: "wrap", rowGap: 1 }}>
            <SelectField label={t("conditions.kind", { n: index + 1 })} width="medium" value={condition.kind} onChange={(kind) => change(condition.key, { kind: kind as Kind, params: {} })} options={KINDS.map((k) => ({ value: k, label: t(`conditions.kind.${k}`) }))} />
            <FormControlLabel control={<Switch checked={condition.negated} onChange={(event) => change(condition.key, { negated: event.target.checked })} />} label={t("conditions.negated")} />
            <Tooltip title={t("conditions.remove")}>
              <IconButton aria-label={t("conditions.remove.of", { n: index + 1 })} onClick={() => onChange({ ...listed, conditions: listed.conditions.filter((c) => c.key !== condition.key) })}>
                <Icon name="delete" size="small" />
              </IconButton>
            </Tooltip>
          </Stack>
          <Params condition={condition} refer={refer} onChange={(params) => change(condition.key, { params })} />
        </Stack>
      ))}
      {listed.conditions.length ? (
        <Stack direction="row" spacing={1} sx={{ alignItems: "center" }}>
          <Button variant="outlined" icon="add" onClick={() => onChange({ ...listed, conditions: [...listed.conditions, blank("activities.date")] })}>
            {t("conditions.add")}
          </Button>
        </Stack>
      ) : null}
      <FormControlLabel control={<Switch checked={shown} onChange={(event) => onShown(event.target.checked)} />} label={t("conditions.shown")} />
      <Typography variant="caption" color="text.secondary">
        {t("conditions.shown.hint")}
      </Typography>
    </Stack>
  );
}
