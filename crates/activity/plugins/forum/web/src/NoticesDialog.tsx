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
// @package   kampus-activity-forum
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later

"use client";

/** How much of a forum the person is told of, and whether they are told at once or in one notice a day, of all their forums. */

import FormControlLabel from "@mui/material/FormControlLabel";
import Radio from "@mui/material/Radio";
import RadioGroup from "@mui/material/RadioGroup";
import Stack from "@mui/material/Stack";
import Switch from "@mui/material/Switch";
import Typography from "@mui/material/Typography";
import { useState } from "react";

import { browserApi, FormDialog, useAction, useI18n } from "@kampus/web/host/client";

import { type Following, type Forum, refusals } from "./forum";

/** What somebody may be told of, from less to more. */
const LEVELS = ["mine", "started", "everything"] as const;

/** The props of `NoticesDialog`. */
export interface NoticesDialogProps {
  /** The course module of the forum. */
  readonly module: string;
  readonly kind: Forum["kind"];
  readonly following: Following;
  readonly onClose: () => void;
}

/** `<NoticesDialog module={id} kind="discussions" following={following} onClose={close} />` */
export function NoticesDialog({ module, kind, following, onClose }: NoticesDialogProps) {
  const { t } = useI18n();
  const [told, setTold] = useState(following.told);
  const [daily, setDaily] = useState(following.daily);
  const { busy, run } = useAction({ words: refusals(t), refresh: true });
  const save = async () => {
    const done = await run(
      async () => {
        if (told !== following.told) await browserApi(`/activity_forum/forums/${module}/following`, { method: "PUT", body: { told } });
        if (daily !== following.daily) await browserApi("/activity_forum/following", { method: "PUT", body: { daily } });
      },
      { done: t("activity_forum.notices.saved") },
    );
    if (done) onClose();
  };
  const option = (label: string, hint?: string) => (
    <Stack component="span" sx={{ py: 0.5 }}>
      {label}
      {hint ? (
        <Typography component="span" variant="body2" color="text.secondary">
          {hint}
        </Typography>
      ) : null}
    </Stack>
  );
  return (
    <FormDialog
      open
      title={t("activity_forum.notices.title")}
      lead={following.always ? t("activity_forum.notices.always") : undefined}
      submit={t("activity_forum.save")}
      icon="save"
      busy={busy}
      ready={told !== following.told || daily !== following.daily}
      onSubmit={() => void save()}
      onClose={onClose}
    >
      <RadioGroup aria-label={t("activity_forum.notices.title")} value={told} onChange={(event) => setTold(event.target.value as Following["told"])}>
        {LEVELS.filter((level) => !(following.always && level === "mine") && !(kind === "single" && level === "started")).map((level) => (
          <FormControlLabel
            key={level}
            value={level}
            control={<Radio />}
            label={option(t(`activity_forum.notices.${level === "started" ? `started.${kind}` : level}`), level === "mine" ? t("activity_forum.notices.mine.hint") : undefined)}
          />
        ))}
      </RadioGroup>
      <FormControlLabel control={<Switch checked={daily} onChange={(_, on) => setDaily(on)} />} label={option(t("activity_forum.notices.daily"), t("activity_forum.notices.daily.hint"))} />
    </FormDialog>
  );
}
