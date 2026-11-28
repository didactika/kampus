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

import { Button, RowList, Row, SectionCard, StatusBadge, useToast } from "@kampus/ui";

import { browserApi } from "../../../api/browser";
import type { Me } from "../../../api/types";
import { useI18n } from "../../../i18n/I18nProvider";
import { PageHeader } from "../../shell/PageHeader";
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
  const router = useRouter();
  const toast = useToast();
  const [person, setPerson] = useState<Me | null>(null);
  const [busy, setBusy] = useState(false);
  const rule = ruleOf(group.kind);
  const people = new Set(members.map((m) => m.account)).size;

  async function act(run: () => Promise<unknown>, done: string) {
    setBusy(true);
    try {
      await run();
      toast(done, "success");
      router.refresh();
    } catch {
      toast(t("error.generic"), "danger");
    } finally {
      setBusy(false);
    }
  }

  async function apply() {
    setBusy(true);
    try {
      const applied = await browserApi<{ readonly members: number }>(`/users/system-groups/${group.id}/apply-rule`, { method: "POST" });
      toast(t("admin.groups.applied", { n: applied.members }), "success");
      router.refresh();
    } catch {
      toast(t("error.generic"), "danger");
    } finally {
      setBusy(false);
    }
  }

  return (
    <Stack spacing={2.5}>
      <PageHeader
        title={group.name}
        lead={rule ? ruleText(t, rule) : t("admin.groups.by.hand")}
        meta={t("admin.groups.members.count", { n: people, count: people })}
        back={{ href: "/admin/people/groups", label: t("admin.page.groups") }}
        actions={
          rule ? (
            <Button variant="tonal" icon="sync" busy={busy} onClick={() => void apply()}>
              {t("admin.groups.apply")}
            </Button>
          ) : undefined
        }
      />
      <SectionCard title={t("admin.groups.add")} lead={t("admin.groups.add.lead")}>
        <Stack direction={{ xs: "column", md: "row" }} spacing={1.5} sx={{ alignItems: { md: "flex-end" } }}>
          <AccountPicker campus={campus} value={person} onChange={setPerson} />
          <Button
            variant="filled"
            icon="person_add"
            busy={busy}
            disabled={!person}
            onClick={() => person && void act(() => browserApi(`/users/system-groups/${group.id}/members/${person.id}`, { method: "PUT" }), t("admin.groups.added")).then(() => setPerson(null))}
          >
            {t("admin.groups.add.do")}
          </Button>
        </Stack>
      </SectionCard>
      <SectionCard title={t("admin.groups.members")}>
        {members.length ? (
          <RowList label={t("admin.groups.members")}>
            {members.map((member) => {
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
                      <Button variant="text" tone="danger" size="small" icon="person_remove" busy={busy} onClick={() => void act(() => browserApi(`/users/system-groups/${group.id}/members/${member.account}`, { method: "DELETE" }), t("admin.groups.removed"))}>
                        {t("admin.groups.remove")}
                      </Button>
                    ) : undefined
                  }
                />
              );
            })}
          </RowList>
        ) : (
          <Typography color="text.secondary">{rule ? t("admin.groups.members.none.rule") : t("admin.groups.members.none")}</Typography>
        )}
      </SectionCard>
    </Stack>
  );
}
