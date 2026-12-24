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
 * A system group: its rule, applied when asked, and its members by name with where each membership comes from; a
 * person is added by hand from a search, and a member added by hand is taken out.
 */

import Stack from "@mui/material/Stack";
import Typography from "@mui/material/Typography";
import { useRouter } from "next/navigation";
import { useState } from "react";

import { Button, ConfirmDialog, RowList, Row, SectionCard, StatusBadge, useToast } from "@kampus/ui";

import { browserApi } from "../../../api/browser";
import type { Me } from "../../../api/types";
import { useI18n } from "../../../i18n/I18nProvider";
import { usePages } from "../../lists/ListPager";
import { PageHeader } from "../../shell/PageHeader";
import { useAction } from "../../shell/useAction";
import { AccountPicker } from "../roles/AccountPicker";
import { accountName } from "../people/words";
import { type GroupView, ruleOf, ruleText } from "./words";

/** A member of a group with the account it is. */
export interface MemberView {
  readonly account: string;
  readonly origin: "manual" | "rule" | "sync";
  readonly person: Me | null;
}

/** `<GroupMembers campus={campus} group={group} members={members} />` */
export function GroupMembers({ campus, group, members }: { readonly campus: string; readonly group: GroupView; readonly members: readonly MemberView[] }) {
  const { t } = useI18n();
  const toast = useToast();
  const router = useRouter();
  const { busy, run } = useAction({ refresh: true, words: { "users.group_member_owned": t("admin.groups.member.owned"), "users.group_in_use": t("admin.groups.delete.used") } });
  const [deleting, setDeleting] = useState(false);
  const [person, setPerson] = useState<Me | null>(null);
  const rule = ruleOf(group.kind);
  const people = new Set(members.map((m) => m.account)).size;

  const add = (chosen: Me) =>
    run(
      async () => {
        await browserApi(`/users/system-groups/${group.id}/members/${chosen.id}`, { method: "PUT" });
        setPerson(null);
      },
      { done: t("admin.groups.added") },
    );
  const remove = (member: MemberView) => run(() => browserApi(`/users/system-groups/${group.id}/members/${member.account}`, { method: "DELETE" }), { done: t("admin.groups.removed") });

  const apply = () =>
    run(async () => {
      const applied = await browserApi<{ readonly members: number }>(`/users/system-groups/${group.id}/apply-rule`, { method: "POST" });
      toast(t("admin.groups.applied", { n: applied.members }), "success");
    });
  const drop = () =>
    run(
      async () => {
        await browserApi(`/users/system-groups/${group.id}`, { method: "DELETE" });
        router.push("/admin/people/groups");
      },
      { done: t("admin.groups.deleted") },
    ).finally(() => setDeleting(false));
  const { shown, pager } = usePages(members);

  return (
    <Stack spacing={2.5}>
      <PageHeader
        title={group.name}
        lead={rule ? ruleText(t, rule) : t("admin.groups.by.hand")}
        meta={t("admin.groups.members.count", { n: people, count: people })}
        back={{ href: "/admin/people/groups", label: t("admin.page.groups") }}
        actions={
          <>
            {rule ? (
              <Button variant="tonal" icon="sync" busy={busy} onClick={() => void apply()}>
                {t("admin.groups.apply")}
              </Button>
            ) : null}
            <Button variant="text" tone="danger" icon="delete" busy={busy} onClick={() => setDeleting(true)}>
              {t("admin.groups.delete")}
            </Button>
          </>
        }
      />
      <SectionCard title={t("admin.groups.add")} lead={t("admin.groups.add.lead")}>
        <Stack direction={{ xs: "column", sm: "row" }} spacing={1.5} sx={{ alignItems: { sm: "flex-end" }, flexWrap: "wrap" }}>
          <AccountPicker campus={campus} value={person} onChange={setPerson} />
          <Button
            variant="filled"
            icon="person_add"
            busy={busy}
            disabled={!person}
            onClick={() => person && void add(person)}
          >
            {t("admin.groups.add.do")}
          </Button>
        </Stack>
      </SectionCard>
      <SectionCard title={t("admin.groups.members")}>
        {members.length ? (
          <>
            <RowList label={t("admin.groups.members")}>
              {shown.map((member) => {
                const name = member.person ? accountName(member.person) : member.account;
                return (
                  <Row
                    key={`${member.account}-${member.origin}`}
                    icon="person"
                    title={name}
                    meta={
                      <Stack direction="row" spacing={1} sx={{ alignItems: "center" }}>
                        {member.person?.email && member.person.email !== name ? <span>{member.person.email}</span> : null}
                        <StatusBadge label={t(`admin.groups.origin.${member.origin}`)} tone={member.origin === "manual" ? "neutral" : "info"} />
                      </Stack>
                    }
                    actions={
                      member.origin === "manual" ? (
                        <Button variant="text" tone="danger" size="small" icon="person_remove" busy={busy} onClick={() => void remove(member)}>
                          {t("admin.groups.remove")}
                        </Button>
                      ) : undefined
                    }
                  />
                );
              })}
            </RowList>
            {pager}
          </>
        ) : (
          <Typography color="text.secondary">{rule ? t("admin.groups.members.none.rule") : t("admin.groups.members.none")}</Typography>
        )}
      </SectionCard>
      <ConfirmDialog open={deleting} title={t("admin.groups.delete")} confirmLabel={t("admin.groups.delete")} cancelLabel={t("action.cancel")} tone="danger" busy={busy} onClose={() => setDeleting(false)} onConfirm={() => void drop()}>
        {t("admin.groups.delete.lead", { name: group.name })}
      </ConfirmDialog>
    </Stack>
  );
}
