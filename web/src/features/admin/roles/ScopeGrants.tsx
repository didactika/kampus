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
 * The roles given in one category or course and what is below it: who holds which role there, given by hand or by a
 * module (an enrolment, a rule of a group); a role is given to a person found by a search, and one given by hand is
 * taken back.
 */

import Stack from "@mui/material/Stack";
import Typography from "@mui/material/Typography";
import { useRouter } from "next/navigation";
import { useState } from "react";

import { Button, RowList, Row, SectionCard, SelectField, StatusBadge, useToast } from "@kampus/ui";

import { browserApi } from "../../../api/browser";
import type { GrantView, Me, RoleView } from "../../../api/types";
import { useI18n } from "../../../i18n/I18nProvider";
import { accountName } from "../people/words";
import { AccountPicker } from "./AccountPicker";
import { roleName } from "./words";

/** The props of `ScopeGrants`. */
export interface ScopeGrantsProps {
  readonly campus: string;
  readonly scope: string;
  /** The kind of the scope: only the roles that may be given there are offered. */
  readonly kind: "category" | "course";
  readonly grants: readonly GrantView[];
  readonly roles: readonly RoleView[];
  /** The people who hold the grants, by account. */
  readonly people: Readonly<Record<string, Me>>;
}

/** `<ScopeGrants campus={campus} scope={course} kind="course" grants={grants} roles={roles} people={people} />` */
export function ScopeGrants({ campus, scope, kind, grants, roles: all, people }: ScopeGrantsProps) {
  const { t } = useI18n();
  const router = useRouter();
  const toast = useToast();
  const roles = all.filter((r) => r.kinds.includes(kind));
  const [person, setPerson] = useState<Me | null>(null);
  const [role, setRole] = useState(roles[0]?.id ?? "");
  const [busy, setBusy] = useState(false);
  const names = new Map(all.map((r) => [r.id, roleName(t, r)]));
  const here = grants.filter((g) => g.scope === scope);

  async function act(run: () => Promise<unknown>, done: string) {
    setBusy(true);
    try {
      await run();
      toast(done, "success");
      setPerson(null);
      router.refresh();
    } catch {
      toast(t("error.generic"), "danger");
    } finally {
      setBusy(false);
    }
  }

  return (
    <Stack spacing={2.5}>
      <SectionCard title={t("admin.scope.grants.give")} lead={t("admin.scope.grants.give.lead")}>
        <Stack direction={{ xs: "column", md: "row" }} spacing={1.5} sx={{ alignItems: { md: "flex-end" } }}>
          <AccountPicker campus={campus} value={person} onChange={setPerson} />
          <SelectField label={t("admin.scope.grants.role")} width="medium" value={role} onChange={setRole} options={roles.map((r) => ({ value: r.id, label: roleName(t, r) }))} />
          <Button
            variant="filled"
            icon="add_moderator"
            busy={busy}
            disabled={!person || !role}
            onClick={() => person && void act(() => browserApi(`/access/scopes/${scope}/grants`, { method: "POST", body: { role, principal: person.id } }), t("admin.scope.grants.given"))}
          >
            {t("admin.scope.grants.do")}
          </Button>
        </Stack>
      </SectionCard>
      <SectionCard title={t("admin.scope.grants.title")}>
        {here.length ? (
          <RowList label={t("admin.scope.grants.title")}>
            {here.map((grant) => {
              const holder = people[grant.principal];
              return (
                <Row
                  key={grant.id}
                  icon="shield_person"
                  title={holder ? accountName(holder) : grant.principal}
                  meta={
                    <Stack direction="row" spacing={1} sx={{ alignItems: "center", flexWrap: "wrap" }}>
                      <span>{names.get(grant.role) ?? grant.role}</span>
                      {grant.origin !== "manual" ? <StatusBadge label={t("admin.scope.grants.by.module")} tone="info" /> : null}
                    </Stack>
                  }
                  actions={
                    grant.origin === "manual" ? (
                      <Button variant="text" tone="danger" size="small" icon="remove_moderator" busy={busy} onClick={() => void act(() => browserApi(`/access/grants/${grant.id}`, { method: "DELETE" }), t("admin.scope.grants.taken"))}>
                        {t("admin.scope.grants.take")}
                      </Button>
                    ) : undefined
                  }
                />
              );
            })}
          </RowList>
        ) : (
          <Typography color="text.secondary">{t("admin.scope.grants.none")}</Typography>
        )}
      </SectionCard>
    </Stack>
  );
}
