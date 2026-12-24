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

/** The settings a course module keeps for its type, each with the field of its kind, in groups. */

import FormControlLabel from "@mui/material/FormControlLabel";
import Stack from "@mui/material/Stack";
import Switch from "@mui/material/Switch";
import Typography from "@mui/material/Typography";
import { useId } from "react";

import { useI18n } from "../../../i18n/I18nProvider";
import { settingHint, settingName } from "../../../i18n/names";
import { problemOf } from "../../admin/settings/format";
import { SettingControl } from "../../admin/settings/SettingControl";
import { groupsOf } from "./type-settings";
import type { ModuleType } from "./types";

/** The props of `TypeSettings`. */
export interface TypeSettingsProps {
  readonly type: ModuleType;
  /** The scope of the course module, for the files inside its texts. */
  readonly scope: string;
  readonly values: Readonly<Record<string, unknown>>;
  /** What the course refused of them, by `settings.<key>`. */
  readonly problems?: Readonly<Record<string, string>>;
  readonly onChange: (values: Readonly<Record<string, unknown>>) => void;
  readonly disabled: boolean;
}

/** `<TypeSettings type={type} scope={module.scope} values={settings} onChange={set} disabled={busy} />` */
export function TypeSettings({ type, scope, values, problems = {}, onChange, disabled }: TypeSettingsProps) {
  const { t } = useI18n();
  const id = useId();
  return groupsOf(type.settings).map((group) => (
    <Stack key={group.code} component="section" spacing={2.5} aria-label={group.code === "about" ? undefined : t(`builder.group.${group.code}`)}>
      {group.code === "about" ? null : (
        <Typography variant="h6" component="h3" sx={{ borderTop: 1, borderColor: "divider", pt: 2 }}>
          {t(`builder.group.${group.code}`)}
        </Typography>
      )}
      {group.settings.map((setting) => {
        const key = `${type.code}.${setting.key}`;
        const name = settingName(t, key, setting.key);
        const hint = settingHint(t, key);
        const ids = { name: `${id}-${setting.key}`, hint: `${id}-${setting.key}-hint` };
        const value = values[setting.key] ?? "";
        const problem = value === "" ? null : problemOf(setting, value);
        const refused = problems[`settings.${setting.key}`];
        const change = (next: unknown) => onChange({ ...values, [setting.key]: next });
        const wrong =
          problem && "max" in setting.kind ? ("min" in setting.kind ? t("admin.range", { min: setting.kind.min, max: setting.kind.max }) : t("admin.length", { max: setting.kind.max })) : refused;
        const told = wrong ? (
          <Typography variant="caption" color="error" role="alert">
            {wrong}
          </Typography>
        ) : null;
        // On or off is a switch with its name beside it, as those of every activity.
        if (setting.kind.type === "boolean") {
          return (
            <Stack key={setting.key} spacing={0.5}>
              <FormControlLabel
                disabled={disabled}
                control={<Switch checked={value === true} onChange={(event) => change(event.target.checked)} slotProps={{ input: { "aria-labelledby": ids.name, "aria-describedby": hint ? ids.hint : undefined } }} />}
                label={<span id={ids.name}>{name}</span>}
              />
              {hint ? (
                <Typography variant="body2" color="text.secondary" id={ids.hint}>
                  {hint}
                </Typography>
              ) : null}
              {told}
            </Stack>
          );
        }
        return (
          <Stack key={setting.key} spacing={0.75}>
            <Typography variant="subtitle2" id={ids.name}>
              {name}
            </Typography>
            {hint ? (
              <Typography variant="body2" color="text.secondary" id={ids.hint}>
                {hint}
              </Typography>
            ) : null}
            <SettingControl
              setting={{ key, kind: setting.kind, summary: name }}
              value={value}
              onChange={change}
              disabled={disabled}
              labelledBy={ids.name}
              describedBy={hint ? ids.hint : ids.name}
              invalid={Boolean(wrong)}
              installed={{}}
              scope={scope}
              lines
            />
            {told}
          </Stack>
        );
      })}
    </Stack>
  ));
}
