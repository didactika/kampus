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
 * taken back. A role may be given for a time; given again to who holds it, it takes the time it says.
 */

import Stack from "@mui/material/Stack";
import Typography from "@mui/material/Typography";
import { useMemo, useState } from "react";

import { Button, RowList, Row, SectionCard, SelectField, StatusBadge, TextField } from "@kampus/ui";

import { browserApi } from "../../../api/browser";
import type { GrantView, Me, RoleView } from "../../../api/types";
import { useI18n } from "../../../i18n/I18nProvider";
import { momentOf } from "../../../i18n/moments";
import { usePages } from "../../lists/ListPager";
import { useAction } from "../../shell/useAction";
import { accountName } from "../people/words";
import { AccountPicker } from "./AccountPicker";
import { GIVEN_BY_MODULES, roleName } from "./words";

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
  /** The names of people known from the place itself, by account, for whoever does not see the accounts of the campus. */
  readonly names?: Readonly<Record<string, string>>;
  /** Whether the reader gives roles here to the people of the campus. */
  readonly gives?: boolean;
  /** Whether they take back those given by hand. */
  readonly takes?: boolean;
}

/** `<ScopeGrants campus={campus} scope={course} kind="course" grants={grants} roles={roles} people={people} />` */
export function ScopeGrants({ campus, scope, kind, grants, roles: all, people, names: known = {}, gives = true, takes = true }: ScopeGrantsProps) {
  const { t, day, timeZone } = useI18n();
  const { busy, run, problems, forget } = useAction({ refresh: true, words: { "access.grant_period": t("admin.scope.grants.period.wrong") } });
  const [period, setPeriod] = useState({ from: "", until: "" });
  const roles = all.filter((r) => r.kinds.includes(kind));
  const [person, setPerson] = useState<Me | null>(null);
  const [role, setRole] = useState(roles[0]?.id ?? "");
  const names = new Map(all.map((r) => [r.id, roleName(t, r)]));
  const here = useMemo(() => grants.filter((g) => g.scope === scope), [grants, scope]);
  const { shown, pager } = usePages(here);
  const more = here.filter((grant) => grant.origin !== "manual").length >= GIVEN_BY_MODULES;

  /** From when and until when a role is held, when it is not for good from the start. */
  const held = (grant: GrantView) =>
    [Date.parse(grant.valid_from) > Date.now() ? t("admin.grants.since", { date: day(grant.valid_from) }) : null, grant.valid_until ? t("admin.grants.until", { date: day(grant.valid_until) }) : null].filter(Boolean).join(" · ");

  const give = (to: Me) =>
    run(
      async () => {
        const body = { role, principal: to.id, from: momentOf(period.from, timeZone), until: momentOf(period.until, timeZone) };
        await browserApi(`/access/scopes/${scope}/grants`, { method: "POST", body });
        setPerson(null);
        setPeriod({ from: "", until: "" });
      },
      { done: t("admin.scope.grants.given") },
    );

  return (
    <Stack spacing={2.5}>
      {gives ? (
      <SectionCard title={t("admin.scope.grants.give")} lead={t("admin.scope.grants.give.lead")}>
        <Stack direction={{ xs: "column", sm: "row" }} spacing={1.5} sx={{ alignItems: { sm: "flex-end" }, flexWrap: "wrap" }}>
          <AccountPicker campus={campus} value={person} onChange={setPerson} />
          <SelectField label={t("admin.scope.grants.role")} width="medium" value={role} onChange={setRole} options={roles.map((r) => ({ value: r.id, label: roleName(t, r) }))} />
          <TextField label={t("admin.scope.grants.from")} type="datetime-local" width="medium" value={period.from} onChange={(event) => setPeriod({ ...period, from: event.target.value })} />
          <TextField
            label={t("admin.scope.grants.until")}
            type="datetime-local"
            width="medium"
            value={period.until}
            error={problems["until"]}
            onChange={(event) => {
              forget("until");
              setPeriod({ ...period, until: event.target.value });
            }}
          />
          <Button variant="filled" icon="add_moderator" busy={busy} disabled={!person || !role} onClick={() => person && void give(person)}>
            {t("admin.scope.grants.do")}
          </Button>
        </Stack>
      </SectionCard>
      ) : null}
      <SectionCard title={t("admin.scope.grants.title")}>
        {here.length ? (
          <RowList label={t("admin.scope.grants.title")}>
            {shown.map((grant) => {
              const holder = people[grant.principal];
              return (
                <Row
                  key={grant.id}
                  icon="shield_person"
                  title={holder ? accountName(holder) : (known[grant.principal] ?? t("admin.log.someone"))}
                  meta={
                    <Stack direction="row" spacing={1} sx={{ alignItems: "center", flexWrap: "wrap" }}>
                      <span>{names.get(grant.role) ?? grant.role}</span>
                      {held(grant) ? <span>{held(grant)}</span> : null}
                      {grant.origin !== "manual" ? <StatusBadge label={t("admin.scope.grants.by.module")} tone="info" /> : null}
                    </Stack>
                  }
                  actions={
                    takes && grant.origin === "manual" ? (
                      <Button variant="text" tone="danger" size="small" icon="remove_moderator" busy={busy} onClick={() => void run(() => browserApi(`/access/grants/${grant.id}`, { method: "DELETE" }), { done: t("admin.scope.grants.taken") })}>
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
        {pager}
        {more ? (
          <Typography variant="body2" color="text.secondary" sx={{ mt: 1.5 }}>
            {t("admin.scope.grants.more", { n: GIVEN_BY_MODULES })}
          </Typography>
        ) : null}
      </SectionCard>
    </Stack>
  );
}
