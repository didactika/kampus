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
 * What the campus turns on for its people: for each type of notification and each channel, whether people receive it
 * unless they choose otherwise, and whether they may choose. Each change is saved at once.
 */

import IconButton from "@mui/material/IconButton";
import Stack from "@mui/material/Stack";
import Switch from "@mui/material/Switch";
import Table from "@mui/material/Table";
import TableBody from "@mui/material/TableBody";
import TableCell from "@mui/material/TableCell";
import TableHead from "@mui/material/TableHead";
import TableRow from "@mui/material/TableRow";
import Tooltip from "@mui/material/Tooltip";
import Typography from "@mui/material/Typography";
import { useState } from "react";

import { Icon, ScrollRegion, SectionCard } from "@kampus/ui";

import { browserApi } from "../../../api/browser";
import { useI18n } from "../../../i18n/I18nProvider";
import { describe } from "../../notifications/describe";
import { useAction } from "../../shell/useAction";
import type { CampusDefault, TypeChannel } from "./types";

/** The props of `Defaults`. */
export interface DefaultsProps {
  readonly campus: string;
  /** Every type with the channels it may leave by. */
  readonly types: readonly TypeChannel[];
  /** What the campus set. */
  readonly defaults: readonly CampusDefault[];
}

/** `<Defaults campus={campus} types={types} defaults={defaults} />` */
export function Defaults({ campus, types, defaults }: DefaultsProps) {
  const { t, or } = useI18n();
  const { run } = useAction();
  const [set, setSet] = useState(defaults);
  const codes = [...new Set(types.map((type) => type.type))];
  const channels = [...new Set(types.map((type) => type.channel))];
  const label = (channel: string) => or(`channel.${channel}`, channel);
  const of = (type: string, channel: string) => set.find((d) => d.type === type && d.channel === channel) ?? null;

  async function save(type: TypeChannel, change: { readonly enabled: boolean; readonly locked: boolean }) {
    const next: CampusDefault = { type: type.type, channel: type.channel, ...change };
    const isIt = (d: CampusDefault) => d.type === type.type && d.channel === type.channel;
    const before = set.find(isIt);
    const put = (one: CampusDefault | undefined) => setSet((list) => [...list.filter((d) => !isIt(d)), ...(one ? [one] : [])]);
    put(next);
    // Only this one goes back when it could not be saved: others may have changed meanwhile.
    if (!(await run(() => browserApi(`/notify/campuses/${campus}/defaults`, { method: "PUT", body: next }), { done: t("admin.notifications.saved") }))) put(before);
  }

  return (
    <SectionCard icon="notifications" title={t("admin.notifications.defaults")} lead={t("admin.notifications.defaults.lead")}>
      <ScrollRegion label={t("admin.notifications.defaults")}>
        <Table size="small">
          <TableHead>
            <TableRow>
              <TableCell scope="col">{t("prefs.type")}</TableCell>
              {channels.map((channel) => (
                <TableCell key={channel} scope="col" align="center">
                  {label(channel)}
                </TableCell>
              ))}
            </TableRow>
          </TableHead>
          <TableBody>
            {codes.map((code) => (
              <TableRow key={code} hover>
                <TableCell component="th" scope="row">
                  <Typography variant="body2">{describe(t, code)}</Typography>
                </TableCell>
                {channels.map((channel) => {
                  const type = types.find((one) => one.type === code && one.channel === channel);
                  if (!type) return <TableCell key={channel} />;
                  const chosen = of(code, channel);
                  const enabled = chosen?.enabled ?? type.enabled;
                  const locked = type.required || (chosen?.locked ?? false);
                  const name = `${describe(t, code)}, ${label(channel)}`;
                  return (
                    <TableCell key={channel} align="center">
                      <Stack direction="row" spacing={0.25} sx={{ alignItems: "center", justifyContent: "center" }}>
                        <Switch size="small" checked={type.required || enabled} disabled={type.required} onChange={(event) => void save(type, { enabled: event.target.checked, locked: chosen?.locked ?? false })} slotProps={{ input: { "aria-label": t("admin.notifications.on", { name }) } }} />
                        <Tooltip title={type.required ? t("admin.notifications.required") : locked ? t("admin.notifications.locked") : t("admin.notifications.free")}>
                          <span>
                            <IconButton size="small" disabled={type.required} aria-pressed={locked} aria-label={t("admin.notifications.lock", { name })} onClick={() => void save(type, { enabled, locked: !locked })}>
                              <Icon name={locked ? "lock" : "lock_open"} size="small" />
                            </IconButton>
                          </span>
                        </Tooltip>
                      </Stack>
                    </TableCell>
                  );
                })}
              </TableRow>
            ))}
          </TableBody>
        </Table>
      </ScrollRegion>
    </SectionCard>
  );
}
