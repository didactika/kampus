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
 * What happened in the campus, or in a category or a course of it, newest first: what it was, who did it, to whom, where
 * and when, kept by person, by what happened and by days in the address, so a search of it can be shared.
 */

import Stack from "@mui/material/Stack";
import MuiLink from "@mui/material/Link";
import Link from "next/link";
import type { ReactNode } from "react";

import { Button, Row, RowList, SectionCard, SelectField, TextField } from "@kampus/ui";

import { browserApi } from "../../../api/browser";
import { isAbsent } from "../../../api/problem";
import type { AuditedType, AuditEntry, Person } from "../../../api/types";
import { useI18n } from "../../../i18n/I18nProvider";
import { useAddress } from "../../lists/useAddress";
import { usePagedRead } from "../../lists/usePagedRead";
import { EmptyState } from "../../shell/EmptyState";
import { Failure } from "../../shell/Failure";
import { useRead } from "../../shell/useRead";
import { NOBODY } from "../people/by-id";
import { accountName } from "../people/words";
import { AccountPicker } from "../roles/AccountPicker";
import { roleName } from "../roles/words";
import { type Ask, EVERYTHING, logAddress, type LogAsked, type LogPage, withNames } from "./log";
import { byModule, eventName } from "./words";

/** What the browser asks of a part the person may not see. */
const ask: Ask = async (path, fallback) => {
  try {
    return await browserApi(path);
  } catch (failure) {
    if (isAbsent(failure)) return fallback;
    throw failure;
  }
};

/** The props of `ActivityLog`. */
export interface ActivityLogProps {
  readonly campus: string;
  /** Whose log it is: the campus, a category or a course. */
  readonly scope: string;
  /** What the log keeps. */
  readonly types: readonly AuditedType[];
  /** The first page, and where the server read it. */
  readonly address: string;
  readonly first: LogPage;
  /** Whether the reader sees the accounts of the campus, and so finds a person and opens their page. */
  readonly accounts?: boolean;
  /** The names of people the reader knows from the place itself, by account, for whoever does not see those of the campus. */
  readonly names?: Readonly<Record<string, string>>;
}

/** Where an entry happened, when it is another place than the one the log is of. */
function Where({ entry, places, scope }: { readonly entry: AuditEntry; readonly places: LogPage["places"]; readonly scope: string }) {
  const { t } = useI18n();
  const place = entry.scope && entry.scope !== scope ? places[entry.scope] : undefined;
  if (!place) return null;
  const href = place.course ? `/courses/${place.course}` : `/admin/courses/categories/${place.category}`;
  return (
    <span>
      {t(place.course ? "admin.log.course" : "admin.log.category")}{" "}
      <MuiLink component={Link} href={href} underline="always">
        {place.name}
      </MuiLink>
    </span>
  );
}

/** Whom an entry is about, when it is somebody else than who did it. */
function About({ entry, known }: { readonly entry: AuditEntry; readonly known: (id: string | null | undefined) => ReactNode }) {
  const { t } = useI18n();
  const about = [entry.subject, entry.object].find((id) => id && id !== entry.actor && known(id));
  return about ? (
    <span>
      {t("admin.log.about")} {known(about)}
    </span>
  ) : null;
}

/** `<ActivityLog campus={campus} scope={course} types={types} address={address} first={page} />` */
export function ActivityLog({ campus, scope, types, address, first, accounts = true, names = {} }: ActivityLogProps) {
  const { t, language, timeZone, date } = useI18n();
  const [asked, change] = useAddress<keyof LogAsked>(EVERYTHING);
  const { page, reading, failure, again, pager } = usePagedRead<LogPage>(logAddress(scope, asked, timeZone), { address, page: first }, async (path) => withNames(campus, scope, await browserApi(path), ask));
  const { data: found } = useRead<{ readonly items: readonly Person[] }>(asked.person ? `/users/campuses/${campus}/accounts?limit=1&ids=${asked.person}` : null, (path) => ask(path, NOBODY));
  const person = found?.items[0] ?? null;
  const filtered = Object.values(asked).some(Boolean);
  const summaries = new Map(types.map((type) => [type.code, type.summary]));
  const known = (id: string | null | undefined): ReactNode => {
    const account = id ? page.people[id] : undefined;
    if (id && !account) return names[id] ?? null;
    return account ? (
      <MuiLink component={Link} href={`/admin/people/${account.id}`} underline="always">
        {accountName(account)}
      </MuiLink>
    ) : null;
  };
  const role = (entry: AuditEntry): string | null => {
    const named = page.roles[entry.involved["role"] ?? ""];
    return named ? roleName(t, named) : null;
  };

  return (
    <SectionCard icon="history" title={t("admin.log.title")} lead={t("admin.log.lead")}>
      <Stack spacing={2}>
        {accounts ? <AccountPicker campus={campus} label={t("admin.log.person")} value={person} onChange={(account) => change({ person: account?.id ?? "" })} /> : null}
        <Stack direction={{ xs: "column", sm: "row" }} spacing={2} useFlexGap sx={{ flexWrap: "wrap", alignItems: { sm: "flex-end" } }}>
          <SelectField
            label={t("admin.log.type")}
            width="medium"
            value={asked.type}
            onChange={(type) => change({ type })}
            options={[{ value: "", label: t("admin.log.type.any") }, ...byModule(t, language, types, (type) => eventName(t, type.code, type.summary))]}
            searchPlaceholder={t("admin.log.type.search")}
            noMatch={t("admin.log.type.none")}
          />
          <TextField label={t("admin.log.from")} type="date" width="short" value={asked.from} onChange={(event) => change({ from: event.target.value })} />
          <TextField label={t("admin.log.until")} type="date" width="short" value={asked.until} onChange={(event) => change({ until: event.target.value })} />
          <Button variant="text" icon="filter_alt_off" disabled={!filtered} onClick={() => change(EVERYTHING)}>
            {t("admin.log.clear")}
          </Button>
        </Stack>
        {failure ? <Failure error={failure as Error} onRetry={again} /> : null}
        <div aria-busy={reading}>
          {page.items.length ? (
            <RowList label={t("admin.log.title")}>
              {page.items.map((entry) => (
                <Row
                  key={entry.id}
                  title={eventName(t, entry.code, summaries.get(entry.code) ?? entry.summary)}
                  meta={
                    <Stack direction="row" useFlexGap sx={{ flexWrap: "wrap", columnGap: 2, rowGap: 0.5 }}>
                      <span suppressHydrationWarning>{date(entry.at)}</span>
                      <span>
                        {t("admin.log.by")} {entry.actor ? (known(entry.actor) ?? t("admin.log.someone")) : t("admin.log.system")}
                      </span>
                      <About entry={entry} known={known} />
                      {role(entry) ? (
                        <span>
                          {t("admin.log.role")} {role(entry)}
                        </span>
                      ) : null}
                      <Where entry={entry} places={page.places} scope={scope} />
                    </Stack>
                  }
                />
              ))}
            </RowList>
          ) : (
            <EmptyState icon="history" message={t(filtered ? "admin.log.none.asked" : "admin.log.none")} />
          )}
        </div>
        {pager}
      </Stack>
    </SectionCard>
  );
}
