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
 * The field of a setting, built from its kind: a switch for on or off, the options side by side for a short choice and
 * a list for a long one or a time zone, a number with its unit and bounds, a day with its time, a text, and a list of rows with the
 * fields of each. Its name and help are written beside it, so the
 * field is named by them.
 */

import InputAdornment from "@mui/material/InputAdornment";
import OutlinedInput from "@mui/material/OutlinedInput";
import Stack from "@mui/material/Stack";
import Switch from "@mui/material/Switch";
import ToggleButton from "@mui/material/ToggleButton";
import ToggleButtonGroup from "@mui/material/ToggleButtonGroup";
import Typography from "@mui/material/Typography";
import dynamic from "next/dynamic";

import { SelectField } from "@kampus/ui";

import type { ScopeSetting } from "../../../api/types";
import { numberIn } from "../../../i18n/decimals";
import { useI18n } from "../../../i18n/I18nProvider";
import { momentInput, momentOf, zoneChoices } from "../../../i18n/moments";
import { componentName, optionName, settingName } from "../../../i18n/names";
import { ContentEditor, RichTextEditor } from "../../editor/LazyRichTextEditor";
import { useDecimal } from "../../shell/DecimalField";
import { unitOf } from "./format";
import type { RowsControlProps } from "./RowsControl";

/** The field of a list, loaded only where a setting is one. */
const RowsControl = dynamic<RowsControlProps>(() => import("./RowsControl").then((module) => module.RowsControl));

/** The most options shown side by side, and the longest name each may have; others are a list. */
const SIDE_BY_SIDE = 3;
const SHORT = 14;

/** From how many characters a text that may have several lines is given room for them. */
const LONG = 200;

/** The props of `SettingControl`. */
export interface SettingControlProps {
  readonly setting: Pick<ScopeSetting, "key" | "kind" | "summary">;
  readonly value: unknown;
  readonly onChange: (value: unknown) => void;
  readonly disabled: boolean;
  /** The ids of its name and of its help. */
  readonly labelledBy: string;
  readonly describedBy: string;
  readonly invalid: boolean;
  /** The codes of the installed plugins of each type, for a setting that chooses one. */
  readonly installed: Readonly<Record<string, readonly string[]>>;
  /** Whether a long text may have several lines; the settings of a scope are of one, such as a list with commas. */
  readonly lines?: boolean;
  /** The scope of what the setting is of, for the files inside its text. */
  readonly scope?: string;
}

/** `<SettingControl setting={s} value={v} onChange={…} disabled={false} labelledBy="…" describedBy="…" invalid={false} />` */
export function SettingControl({ setting, value, onChange, disabled, labelledBy, describedBy, invalid, installed, lines = false, scope = "" }: SettingControlProps) {
  const { t, timeZone } = useI18n();
  const decimal = useDecimal(typeof value === "number" ? value : "", (text) => onChange(numberIn(text)));
  const kind = setting.kind;
  const aria = { "aria-labelledby": labelledBy, "aria-describedby": describedBy };
  if (kind.type === "boolean") {
    return (
      <Stack direction="row" spacing={1} sx={{ alignItems: "center" }}>
        <Switch checked={value === true} disabled={disabled} onChange={(event) => onChange(event.target.checked)} slotProps={{ input: aria }} />
        <Typography variant="body2" color={value === true ? "text.primary" : "text.secondary"} sx={{ fontWeight: 600 }} aria-hidden>
          {value === true ? t("admin.on") : t("admin.off")}
        </Typography>
      </Stack>
    );
  }
  if (kind.type === "plugin") {
    const codes = installed[kind.of] ?? [];
    const current = String(value ?? "");
    const options = (codes.includes(current) || !current ? codes : [current, ...codes]).map((code) => ({ value: code, label: componentName(t, code) }));
    return <SelectField label={settingName(t, setting.key, setting.summary)} width="medium" labelHidden value={current} disabled={disabled} onChange={onChange} options={options} />;
  }
  if (kind.type === "choice") {
    if (kind.options.length > SIDE_BY_SIDE || kind.options.some((option) => optionName(t, setting.key, option).length > SHORT)) {
      return (
        <SelectField
          label={settingName(t, setting.key, setting.summary)}
          width="medium"
          labelHidden
          value={String(value ?? "")}
          disabled={disabled}
          onChange={onChange}
          options={kind.options.map((option) => ({ value: option, label: optionName(t, setting.key, option) }))}
        />
      );
    }
    return (
      <ToggleButtonGroup
        exclusive
        size="small"
        value={String(value ?? "")}
        disabled={disabled}
        onChange={(_, next: string | null) => {
          if (next !== null) onChange(next);
        }}
        {...aria}
        sx={{ flexWrap: "wrap", "& .MuiToggleButton-root": { textTransform: "none", px: 1.5, fontWeight: 600 } }}
      >
        {kind.options.map((option) => (
          <ToggleButton key={option} value={option}>
            {optionName(t, setting.key, option)}
          </ToggleButton>
        ))}
      </ToggleButtonGroup>
    );
  }
  if (kind.type === "time_zone") {
    const zone = String(value ?? "");
    return <SelectField label={settingName(t, setting.key, setting.summary)} width="medium" labelHidden value={zone} disabled={disabled} onChange={onChange} options={zoneChoices(zone)} />;
  }
  if (kind.type === "instant") {
    return (
      <OutlinedInput
        size="small"
        type="datetime-local"
        disabled={disabled}
        error={invalid}
        value={momentInput(typeof value === "string" ? value : "", timeZone)}
        onChange={(event) => onChange(momentOf(event.target.value, timeZone) ?? "")}
        inputProps={{ ...aria, "aria-invalid": invalid || undefined }}
        sx={{ inlineSize: "min(100%, 18rem)" }}
      />
    );
  }
  if (kind.type === "rows") {
    return <RowsControl setting={{ key: setting.key, summary: setting.summary, kind }} value={value} onChange={onChange} disabled={disabled} installed={installed} scope={scope} />;
  }
  if (kind.type === "content") return <ContentEditor value={typeof value === "string" ? value : ""} onChange={onChange} label={settingName(t, setting.key, setting.summary)} scope={scope} />;
  if (kind.type === "integer" || kind.type === "decimal") {
    const unit = unitOf(setting.key);
    return (
      <OutlinedInput
        size="small"
        {...(kind.type === "decimal" ? decimal : { type: "number", value: typeof value === "number" ? String(value) : "", onChange: (event) => onChange(event.target.value === "" ? null : Number(event.target.value)) })}
        disabled={disabled}
        error={invalid}
        autoComplete="off"
        inputProps={{ ...(kind.type === "decimal" ? { inputMode: "decimal" } : { min: kind.min, max: kind.max, step: 1, inputMode: "numeric" }), ...aria, "aria-invalid": invalid || undefined }}
        endAdornment={unit ? <InputAdornment position="end">{t(`admin.unit.${unit}.word`)}</InputAdornment> : undefined}
        sx={{ inlineSize: `calc(${String(kind.max).length + 2}ch + ${unit ? "5.5rem" : "1.5rem"})` }}
      />
    );
  }
  if (kind.type === "rich_text") return <RichTextEditor value={typeof value === "string" ? value : ""} onChange={onChange} label={settingName(t, setting.key, setting.summary)} />;
  const long = lines && kind.max > LONG;
  return (
    <OutlinedInput
      size="small"
      multiline={long}
      minRows={long ? 3 : undefined}
      value={typeof value === "string" ? value : ""}
      disabled={disabled}
      error={invalid}
      onChange={(event) => onChange(event.target.value)}
      inputProps={{ maxLength: kind.max, ...aria, "aria-invalid": invalid || undefined }}
      sx={{ inlineSize: long ? "100%" : kind.max <= 64 ? "min(100%, 18rem)" : "min(100%, 28rem)" }}
    />
  );
}
