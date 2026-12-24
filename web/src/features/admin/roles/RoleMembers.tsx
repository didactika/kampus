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
 * a module did, and a person found by name or email given the role. They are read a page at a time.
 */

import Stack from "@mui/material/Stack";
import Typography from "@mui/material/Typography";
import { useState } from "react";

import { Button, RowList, Row, SectionCard } from "@kampus/ui";

import { browserApi } from "../../../api/browser";
import type { Me, RoleMember, RoleView } from "../../../api/types";
import { useI18n } from "../../../i18n/I18nProvider";
import { componentName } from "../../../i18n/names";
import { useAction } from "../../shell/useAction";
import { statusName } from "../people/words";
import { AccountPicker } from "./AccountPicker";
import { memberName, membersAddress, type MembersPage } from "./members";

/** The props of `RoleMembers`. */
export interface RoleMembersProps {
  readonly campus: string;
  readonly role: RoleView;
  /** The first page of them, as the server read it. */
  readonly first: MembersPage;
}

/** `<RoleMembers campus={campus} role={role} first={page} />` */
export function RoleMembers({ campus, role, first }: RoleMembersProps) {
  const { t, day } = useI18n();
  const { busy, run } = useAction({ refresh: true });
  const [person, setPerson] = useState<Me | null>(null);
  const assignable = role.kinds.includes("campus");

  // The pages after the first one; read again from the start when the first one changes.
  const [further, setFurther] = useState<(MembersPage & { readonly of: MembersPage }) | null>(null);
  const more = further?.of === first ? further : null;
  const members = more ? [...first.items, ...more.items] : first.items;
  const next = more ? more.next : first.next;

  const readMore = () =>
    run(
      async () => {
        const page = await browserApi<MembersPage>(membersAddress(campus, role.id, next));
        setFurther({ of: first, items: [...(more?.items ?? []), ...page.items], next: page.next });
      },
      { refresh: false },
    );

  /** What tells a person apart, how long they hold the role and who gave it. */
  const about = (member: RoleMember) =>
    [
      member.username && member.username !== member.name ? member.username : null,
      member.status === "active" ? null : statusName(t, member.status),
      t("admin.grants.since", { date: day(member.valid_from) }),
      member.valid_until ? t("admin.grants.until", { date: day(member.valid_until) }) : null,
      member.origin_module ? t("admin.grants.module", { module: componentName(t, member.origin_module) }) : null,
    ]
      .filter(Boolean)
      .join(" · ");

  return (
    <SectionCard title={t("admin.roles.members")} lead={assignable ? t("admin.roles.members.lead") : t("admin.roles.members.elsewhere")}>
      <Stack spacing={2}>
        {members.length ? (
          <RowList label={t("admin.roles.members")}>
            {members.map((member) => (
              <Row
                key={member.grant}
                icon="person"
                title={memberName(member)}
                meta={about(member)}
                actions={
                  member.origin_module ? undefined : (
                    <Button variant="text" tone="danger" busy={busy} onClick={() => void run(() => browserApi(`/access/grants/${member.grant}`, { method: "DELETE" }), { done: t("admin.grants.revoked") })}>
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
        {next ? (
          <Button variant="outlined" icon="keyboard_arrow_down" busy={busy} onClick={() => void readMore()} sx={{ alignSelf: "center" }}>
            {t("action.more")}
          </Button>
        ) : null}
        {assignable ? (
          <Stack direction={{ xs: "column", sm: "row" }} spacing={2} sx={{ alignItems: { sm: "flex-start" } }}>
            <AccountPicker campus={campus} value={person} onChange={setPerson} />
            <Button
              variant="filled"
              icon="add"
              busy={busy}
              disabled={!person}
              onClick={() => person && void run(() => browserApi(`/access/scopes/${campus}/grants`, { method: "POST", body: { role: role.id, principal: person.id } }).then(() => setPerson(null)), { done: t("admin.grants.added") })}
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
