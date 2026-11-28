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
 * The people who hold a role in the campus itself: each with since when and whether a module gave it, taken back unless
 * a module did, and a person found by name or email given the role.
 */

import Stack from "@mui/material/Stack";
import Typography from "@mui/material/Typography";
import { useRouter } from "next/navigation";
import { useState } from "react";

import { Button, RowList, Row, SectionCard, useToast } from "@kampus/ui";

import { browserApi } from "../../../api/browser";
import type { GrantView, Me, RoleView } from "../../../api/types";
import { useI18n } from "../../../i18n/I18nProvider";
import { formatDay } from "../../../i18n/translator";
import { accountName } from "../people/words";
import { AccountPicker } from "./AccountPicker";

/** A grant with the account that holds it, when it could be read. */
export interface Held {
  readonly grant: GrantView;
  readonly account: Me | null;
}

/** The props of `RoleMembers`. */
export interface RoleMembersProps {
  readonly campus: string;
  readonly role: RoleView;
  readonly held: readonly Held[];
}

/** `<RoleMembers campus={campus} role={role} held={held} />` */
export function RoleMembers({ campus, role, held }: RoleMembersProps) {
  const { t, language } = useI18n();
  const router = useRouter();
  const toast = useToast();
  const [person, setPerson] = useState<Me | null>(null);
  const [busy, setBusy] = useState(false);
  const assignable = role.kinds.includes("campus");

  async function run(work: () => Promise<unknown>, done: string) {
    setBusy(true);
    try {
      await work();
      toast(t(done), "success");
      setPerson(null);
      router.refresh();
    } catch {
      toast(t("error.generic"), "danger");
    } finally {
      setBusy(false);
    }
  }

  return (
    <SectionCard title={t("admin.roles.members")} lead={assignable ? t("admin.roles.members.lead") : t("admin.roles.members.elsewhere")}>
      <Stack spacing={2}>
        {held.length ? (
          <RowList label={t("admin.roles.members")}>
            {held.map(({ grant, account }) => (
              <Row
                key={grant.id}
                icon="person"
                title={account ? accountName(account) : grant.principal}
                meta={[t("admin.grants.since", { date: formatDay(language, grant.valid_from) }), grant.origin_module ? t("admin.grants.module", { module: grant.origin_module }) : null].filter(Boolean).join(" · ")}
                actions={
                  grant.origin_module ? undefined : (
                    <Button variant="text" tone="danger" busy={busy} onClick={() => void run(() => browserApi(`/access/grants/${grant.id}`, { method: "DELETE" }), "admin.grants.revoked")}>
                      {t("admin.grants.revoke")}
                    </Button>
                  )
                }
              />
            ))}
          </RowList>
        ) : (
          <Typography variant="body2" color="text.secondary">
            {t("admin.roles.members.none")}
          </Typography>
        )}
        {assignable ? (
          <Stack direction={{ xs: "column", sm: "row" }} spacing={2} sx={{ alignItems: { sm: "flex-start" } }}>
            <AccountPicker campus={campus} value={person} onChange={setPerson} />
            <Button
              variant="filled"
              icon="add"
              busy={busy}
              disabled={!person}
              onClick={() => void run(() => browserApi(`/access/scopes/${campus}/grants`, { method: "POST", body: { role: role.id, principal: person!.id } }), "admin.grants.added")}
              sx={{ flex: "none", mt: { sm: 3.5 } }}
            >
              {t("admin.grants.add")}
            </Button>
          </Stack>
        ) : null}
      </Stack>
    </SectionCard>
  );
}
