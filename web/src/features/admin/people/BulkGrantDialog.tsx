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

import Typography from "@mui/material/Typography";
import { useState } from "react";

import { Loading, SelectField, useToast } from "@kampus/ui";

import { browserApi } from "../../../api/browser";
import { each } from "../../../api/each";
import { ApiError } from "../../../api/problem";
import { useI18n } from "../../../i18n/I18nProvider";
import { Failure } from "../../shell/Failure";
import { FormDialog } from "../../shell/FormDialog";
import { useRead } from "../../shell/useRead";
import { roleName } from "../roles/words";

/** What the dialog gives. */
export type BulkGrant = "group" | "role";

/** A group or a role of the campus, as it is offered. */
interface Offered {
  readonly id: string;
  readonly name?: string;
  readonly short_name?: string;
  readonly kinds?: readonly string[];
}

/** `<BulkGrantDialog campus={campus} what="group" accounts={ids} onClose={close} onDone={clear} />` */
export function BulkGrantDialog({ campus, what, accounts, onClose, onDone }: { readonly campus: string; readonly what: BulkGrant | null; readonly accounts: readonly string[]; readonly onClose: () => void; readonly onDone: () => void }) {
  const { t } = useI18n();
  const toast = useToast();
  const [picked, setPicked] = useState("");
  const [busy, setBusy] = useState(false);
  const { data, failure, again } = useRead<readonly Offered[]>(what === "group" ? `/users/scopes/${campus}/system-groups` : what === "role" ? `/access/scopes/${campus}/roles` : null);
  const options = data?.filter((one) => !one.kinds || one.kinds.includes("campus")).map((one) => ({ value: one.id, label: one.short_name ? roleName(t, { short_name: one.short_name }) : (one.name ?? one.id) }));
  const chosen = options?.some((one) => one.value === picked) ? picked : (options?.[0]?.value ?? "");

  async function give() {
    if (!what || !chosen) return;
    setBusy(true);
    // One that already had it counts as done.
    const failed = (
      await each(accounts, (account) =>
        what === "group" ? browserApi(`/users/system-groups/${chosen}/members/${account}`, { method: "PUT" }) : browserApi(`/access/scopes/${campus}/grants`, { method: "POST", body: { role: chosen, principal: account } }),
      )
    ).filter(({ failure: why }) => !(why instanceof ApiError && why.status === 409)).length;
    setBusy(false);
    toast(failed ? t("admin.people.bulk.partial", { n: failed }) : t(`admin.people.give.${what}.done`, { n: accounts.length }), failed ? "danger" : "success");
    onDone();
  }

  return (
    <FormDialog open={what !== null} title={what ? t(`admin.people.give.${what}`) : ""} lead={what ? t(`admin.people.give.${what}.lead`, { n: accounts.length }) : ""} submit={what ? t(`admin.people.give.${what}.do`) : ""} busy={busy} maxWidth="xs" ready={Boolean(chosen)} onSubmit={() => void give()} onClose={onClose}>
      {failure ? (
        <Failure error={failure as Error} onRetry={again} />
      ) : !options ? (
        <Loading label={t("loading")} />
      ) : options.length ? (
        <SelectField label={what === "group" ? t("admin.people.give.group.label") : t("admin.people.give.role.label")} value={chosen} onChange={setPicked} options={options} />
      ) : (
        <Typography color="text.secondary">{what === "group" ? t("admin.people.give.group.none") : t("admin.people.give.role.none")}</Typography>
      )}
    </FormDialog>
  );
}
