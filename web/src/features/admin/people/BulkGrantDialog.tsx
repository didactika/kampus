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
 * Gives the accounts chosen in the list something at once: a place in a system group of the campus, or a role in the
 * campus. The groups or the roles are read when the dialog opens; each account is handled on its own, and one that
 * already had it counts as done.
 */

import Dialog from "@mui/material/Dialog";
import DialogActions from "@mui/material/DialogActions";
import DialogContent from "@mui/material/DialogContent";
import DialogTitle from "@mui/material/DialogTitle";
import Stack from "@mui/material/Stack";
import Typography from "@mui/material/Typography";
import { useEffect, useState } from "react";

import { Button, SelectField, useToast } from "@kampus/ui";

import { browserApi } from "../../../api/browser";
import { ApiError } from "../../../api/problem";
import type { RoleView } from "../../../api/types";
import { useI18n } from "../../../i18n/I18nProvider";
import type { GroupView } from "../groups/words";
import { roleName } from "../roles/words";

/** What the dialog gives. */
export type BulkGrant = "group" | "role";

/** How many accounts are handled at the same time. */
const AT_ONCE = 4;

/** `<BulkGrantDialog campus={campus} what="group" accounts={ids} onClose={close} onDone={clear} />` */
export function BulkGrantDialog({ campus, what, accounts, onClose, onDone }: { readonly campus: string; readonly what: BulkGrant | null; readonly accounts: readonly string[]; readonly onClose: () => void; readonly onDone: () => void }) {
  const { t } = useI18n();
  const toast = useToast();
  const [options, setOptions] = useState<readonly { readonly value: string; readonly label: string }[] | null>(null);
  const [chosen, setChosen] = useState("");
  const [busy, setBusy] = useState(false);

  useEffect(() => {
    if (!what) return undefined;
    let current = true;
    setOptions(null);
    setChosen("");
    const read =
      what === "group"
        ? browserApi<GroupView[]>(`/users/scopes/${campus}/system-groups`).then((groups) => groups.map((g) => ({ value: g.id, label: g.name })))
        : browserApi<RoleView[]>(`/access/scopes/${campus}/roles`).then((roles) => roles.filter((r) => r.kinds.includes("campus")).map((r) => ({ value: r.id, label: roleName(t, r) })));
    read
      .then((list) => {
        if (!current) return;
        setOptions(list);
        setChosen(list[0]?.value ?? "");
      })
      .catch(() => current && setOptions([]));
    return () => {
      current = false;
    };
  }, [what, campus, t]);

  async function give() {
    if (!what || !chosen) return;
    setBusy(true);
    const queue = [...accounts];
    let failed = 0;
    const next = async (): Promise<void> => {
      const account = queue.shift();
      if (account === undefined) return;
      try {
        if (what === "group") await browserApi(`/users/system-groups/${chosen}/members/${account}`, { method: "PUT" });
        else await browserApi(`/access/scopes/${campus}/grants`, { method: "POST", body: { role: chosen, principal: account } });
      } catch (error) {
        if (!(error instanceof ApiError && error.status === 409)) failed += 1;
      }
      return next();
    };
    await Promise.all(Array.from({ length: Math.min(AT_ONCE, queue.length) }, () => next()));
    setBusy(false);
    toast(failed ? t("admin.people.bulk.partial", { n: failed }) : t(`admin.people.give.${what}.done`, { n: accounts.length }), failed ? "danger" : "success");
    onDone();
  }

  return (
    <Dialog open={what !== null} onClose={() => !busy && onClose()} fullWidth maxWidth="xs">
      <DialogTitle>{what ? t(`admin.people.give.${what}`) : ""}</DialogTitle>
      <DialogContent>
        <Stack spacing={2} sx={{ pt: 1 }}>
          <Typography variant="body2" color="text.secondary">
            {what ? t(`admin.people.give.${what}.lead`, { n: accounts.length }) : ""}
          </Typography>
          {options === null ? null : options.length ? (
            <SelectField label={what === "group" ? t("admin.people.give.group.label") : t("admin.people.give.role.label")} value={chosen} onChange={setChosen} options={options} />
          ) : (
            <Typography color="text.secondary">{what === "group" ? t("admin.people.give.group.none") : t("admin.people.give.role.none")}</Typography>
          )}
        </Stack>
      </DialogContent>
      <DialogActions>
        <Button variant="text" disabled={busy} onClick={onClose}>
          {t("changes.discard")}
        </Button>
        <Button variant="filled" icon="check" busy={busy} disabled={!chosen} onClick={() => void give()}>
          {what ? t(`admin.people.give.${what}.do`) : ""}
        </Button>
      </DialogActions>
    </Dialog>
  );
}
