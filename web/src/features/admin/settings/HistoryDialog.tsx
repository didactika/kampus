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

/** The changes of a setting in a scope, newest first: when, who, from what value to what, and whether it was locked. */

import Dialog from "@mui/material/Dialog";
import DialogActions from "@mui/material/DialogActions";
import DialogContent from "@mui/material/DialogContent";
import DialogTitle from "@mui/material/DialogTitle";
import Stack from "@mui/material/Stack";
import Typography from "@mui/material/Typography";
import { useEffect, useState } from "react";

import { Button, Loading, RowList, Row, StatusBadge } from "@kampus/ui";

import { browserApi } from "../../../api/browser";
import { each } from "../../../api/each";
import type { Me, ScopeSetting } from "../../../api/types";
import { useI18n } from "../../../i18n/I18nProvider";
import { settingName } from "../../../i18n/names";
import { Failure } from "../../shell/Failure";
import { useRead } from "../../shell/useRead";
import { accountName } from "../people/words";
import { formatValue } from "./format";

/** A change as the server answers it. */
interface Change {
  readonly actor: string | null;
  readonly before: unknown;
  readonly after: unknown;
  readonly locked: boolean;
  readonly at: string;
}

/** The changes of a setting, with the names of those who made them. */
interface History {
  readonly changes: readonly Change[];
  readonly names: ReadonlyMap<string, string>;
}

/** Reads the changes, and once each whoever made them; one that cannot be read is told by its id. */
async function read(address: string): Promise<History> {
  const changes = await browserApi<Change[]>(address);
  const actors = [...new Set(changes.flatMap((change) => (change.actor ? [change.actor] : [])))];
  const names = new Map<string, string>();
  await each(actors, async (id) => names.set(id, accountName(await browserApi<Me>(`/identity/accounts/${id}`))));
  return { changes, names };
}

/** The props of `HistoryDialog`. */
export interface HistoryDialogProps {
  readonly scope: string;
  /** The setting whose history is open; closed without one. */
  readonly setting: ScopeSetting | null;
  readonly onClose: () => void;
}

/** `<HistoryDialog scope={campus} setting={open} onClose={close} />` */
export function HistoryDialog({ scope, setting: open, onClose }: HistoryDialogProps) {
  const { t, date } = useI18n();
  // The setting last opened, kept while the dialog closes, so its content does not change as it fades.
  const [setting, setSetting] = useState<ScopeSetting | null>(open);
  useEffect(() => {
    if (open) setSetting(open);
  }, [open]);
  const { data, failure, again } = useRead(open && `/settings/scopes/${scope}/${encodeURIComponent(open.key)}/history`, read);
  return (
    <Dialog open={Boolean(open)} onClose={onClose} fullWidth maxWidth="sm">
      <DialogTitle>{setting ? t("admin.history.of", { name: settingName(t, setting.key, setting.summary) }) : null}</DialogTitle>
      <DialogContent>
        {failure ? (
          <Failure error={failure as Error} onRetry={again} />
        ) : !data || !setting ? (
          <Loading label={t("admin.loading")} />
        ) : data.changes.length === 0 ? (
          <Typography color="text.secondary">{t("admin.history.none")}</Typography>
        ) : (
          <RowList label={t("admin.history")}>
            {data.changes.map((change, index) => (
              <Row
                key={`${change.at}-${index}`}
                icon={change.after === null ? "restart_alt" : "edit"}
                title={
                  change.after === null
                    ? change.before === null
                      ? t("admin.history.inherited")
                      : t("admin.history.reset", { value: formatValue(t, setting, change.before) })
                    : change.before === null
                      ? t("admin.history.set", { value: formatValue(t, setting, change.after) })
                      : t("admin.history.changed", { before: formatValue(t, setting, change.before), after: formatValue(t, setting, change.after) })
                }
                meta={
                  <Stack direction="row" spacing={1} sx={{ alignItems: "center", flexWrap: "wrap" }}>
                    <span>{date(change.at)}</span>
                    <span>{change.actor ? data.names.get(change.actor) ?? change.actor : t("admin.history.operator")}</span>
                    {change.locked ? <StatusBadge label={t("admin.locked.here")} tone="accent" /> : null}
                  </Stack>
                }
              />
            ))}
          </RowList>
        )}
      </DialogContent>
      <DialogActions>
        <Button variant="text" onClick={onClose}>
          {t("action.close")}
        </Button>
      </DialogActions>
    </Dialog>
  );
}
