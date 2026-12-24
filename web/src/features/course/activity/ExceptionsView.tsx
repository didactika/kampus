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
 * The exceptions of an activity: other dates, another time or other attempts for a person or a group, listed with their
 * reason, and given, changed and removed. Only what the activity limits may be changed.
 */

import FormControlLabel from "@mui/material/FormControlLabel";
import Radio from "@mui/material/Radio";
import RadioGroup from "@mui/material/RadioGroup";
import Stack from "@mui/material/Stack";
import Typography from "@mui/material/Typography";
import { useState } from "react";

import { Button, Row, RowList, SectionCard, SelectField, TextField } from "@kampus/ui";

import { browserApi } from "../../../api/browser";
import { explain } from "../../../api/explain";
import { useI18n } from "../../../i18n/I18nProvider";
import { FormDialog } from "../../shell/FormDialog";
import { ItemMenu } from "../../shell/ItemMenu";
import { useAction } from "../../shell/useAction";
import { useRead, useSettled } from "../../shell/useRead";
import { EVERYONE, once, peopleAddress, type PeoplePage } from "../participants/types";
import { BLANK, type Exception, valuesOf, type Whom, whomOf, type Written, writtenOf } from "./exceptions";
import type { Limit } from "./places";

/** How many people a search lists. */
const SHOWN = 8;

/** How an exception tells each value it changes. */
const TOLD: Readonly<Record<Limit, string>> = { opens_at: "activity.opens", due_at: "activity.due", cutoff_at: "activity.cutoff", closes_at: "activity.closes", time_limit_seconds: "activity.time", attempts: "activity.attempts" };

/** The props of `ExceptionsView`. */
export interface ExceptionsViewProps {
  readonly course: string;
  readonly module: string;
  /** What the activity limits, which is what an exception may change. */
  readonly limits: readonly Limit[];
  readonly exceptions: readonly Exception[];
  readonly groups: readonly { readonly id: string; readonly name: string }[];
  /** The names of the participants, by account. */
  readonly names: Readonly<Record<string, string>>;
}

/** An exception being given or changed. */
interface Asked {
  readonly whom: Whom;
  readonly written: Written;
  readonly reason: string;
  /** Whether it was opened from the one there is. */
  readonly changing: boolean;
}

/** `<ExceptionsView course={id} module={module} limits={limitsOf(settings)} exceptions={exceptions} groups={groups} names={names} />` */
export function ExceptionsView({ course, module, limits, exceptions, groups, names: known }: ExceptionsViewProps) {
  const { t, date, timeZone } = useI18n();
  const { busy, run, problems, forget } = useAction({ refresh: true, otherwise: t("exceptions.failed") });
  const [asked, setAsked] = useState<Asked | null>(null);
  const [query, setQuery] = useState("");
  /** The people found here, named even when they are beyond those the page was given. */
  const [found, setFound] = useState(known);
  const searching = asked?.whom.kind === "person" && !asked.changing;
  const words = useSettled(query);
  const { data: people, failure } = useRead<PeoplePage>(searching ? peopleAddress(course, { ...EVERYONE, q: words })(SHOWN) : null);
  const names = { ...known, ...found };
  const nameOf = ({ kind, id }: Whom) => (kind === "group" ? groups.find((group) => group.id === id)?.name : names[id]) ?? t(kind === "group" ? "exceptions.for.group" : "exceptions.unknown");
  const oneOf = ({ kind, id }: Whom) => exceptions.find((one) => whomOf(one.target).kind === kind && whomOf(one.target).id === id);
  const there = asked && !asked.changing ? oneOf(asked.whom) : undefined;

  const open = (exception: Exception | null) => {
    forget();
    setQuery("");
    setAsked(exception ? { whom: whomOf(exception.target), written: writtenOf(exception, timeZone), reason: exception.reason ?? "", changing: true } : { whom: { kind: "person", id: "" }, written: BLANK, reason: "", changing: false });
  };
  const told = (exception: Exception) =>
    limits.flatMap((key) => {
      const value = exception[key];
      if (value === null || value === undefined) return [];
      if (key === "time_limit_seconds") return [t(TOLD[key], { n: Math.ceil(Number(value) / 60) })];
      return [key === "attempts" ? t(TOLD[key], { n: Number(value) }) : t(TOLD[key], { date: date(String(value)) })];
    });

  const save = () =>
    asked &&
    void run(
      async () => {
        await browserApi(`/activities/course-modules/${module}/exceptions/${asked.whom.kind === "group" ? "groups" : "accounts"}/${asked.whom.id}`, { method: "PUT", body: { ...valuesOf(asked.written, timeZone), reason: asked.reason.trim() || null } });
        setAsked(null);
      },
      { done: t("exceptions.saved") },
    );

  return (
    <SectionCard
      icon="schedule"
      title={t("activity.page.exceptions")}
      lead={t("exceptions.lead")}
      actions={
        <Button icon="add" onClick={() => open(null)}>
          {t("exceptions.add")}
        </Button>
      }
    >
      {exceptions.length ? (
        <RowList label={t("activity.page.exceptions")}>
          {exceptions.map((exception) => {
            const whom = whomOf(exception.target);
            const name = nameOf(whom);
            return (
              <Row
                key={exception.id}
                icon={whom.kind === "group" ? "groups" : "person"}
                title={name}
                meta={<span suppressHydrationWarning>{[...told(exception), exception.reason].filter(Boolean).join(" · ")}</span>}
                actions={
                  <ItemMenu
                    label={t("builder.actions.of", { name })}
                    disabled={busy}
                    actions={[
                      { label: t("exceptions.edit"), icon: "edit", onSelect: () => open(exception) },
                      { label: t("exceptions.remove"), icon: "delete", danger: true, onSelect: () => void run(() => browserApi(`/activities/exceptions/${exception.id}`, { method: "DELETE" }), { done: t("exceptions.removed") }) },
                    ]}
                  />
                }
              />
            );
          })}
        </RowList>
      ) : (
        <Typography color="text.secondary">{t("exceptions.none")}</Typography>
      )}

      <FormDialog
        open={asked !== null}
        title={asked?.changing ? t("exceptions.change", { name: nameOf(asked.whom) }) : t("exceptions.add")}
        submit={t("exceptions.save")}
        busy={busy}
        ready={Boolean(asked?.whom.id) && limits.some((key) => asked?.written[key].trim())}
        onSubmit={save}
        onClose={() => setAsked(null)}
      >
        {asked && !asked.changing ? (
          <>
            <RadioGroup row aria-label={t("exceptions.for")} value={asked.whom.kind} onChange={(_, kind) => setAsked({ ...asked, whom: { kind: kind as Whom["kind"], id: "" } })}>
              <FormControlLabel value="person" control={<Radio />} label={t("exceptions.for.person")} />
              <FormControlLabel value="group" control={<Radio />} label={t("exceptions.for.group")} />
            </RadioGroup>
            {asked.whom.kind === "group" ? (
              groups.length ? (
                <SelectField label={t("exceptions.group")} width="long" value={asked.whom.id} onChange={(id) => setAsked({ ...asked, whom: { kind: "group", id } })} options={groups.map((group) => ({ value: group.id, label: group.name }))} />
              ) : (
                <Typography color="text.secondary">{t("exceptions.group.none")}</Typography>
              )
            ) : (
              <>
                <TextField label={t("exceptions.person.search")} type="search" width="long" value={query} onChange={(event) => setQuery(event.target.value)} />
                <RadioGroup
                  aria-label={t("exceptions.person.found")}
                  value={asked.whom.id}
                  onChange={(_, id) => {
                    const person = people?.items.find((one) => one.account === id);
                    if (person) setFound({ ...found, [id]: person.name });
                    setAsked({ ...asked, whom: { kind: "person", id } });
                  }}
                  sx={{ maxBlockSize: 240, overflow: "auto", flexWrap: "nowrap" }}
                >
                  {once(people?.items ?? []).map((person) => (
                    <FormControlLabel key={person.account} value={person.account} control={<Radio />} label={person.name} />
                  ))}
                </RadioGroup>
                {people && !people.items.length ? <Typography color="text.secondary" role="status">{t("participants.none.found")}</Typography> : null}
                {failure ? <Typography color="error" role="alert">{explain(t, failure)}</Typography> : null}
              </>
            )}
            {there ? <Typography role="status">{t("exceptions.has")}</Typography> : null}
          </>
        ) : null}
        {asked ? (
          <>
            <Typography variant="body2" color="text.secondary">
              {t("exceptions.value.lead")}
            </Typography>
            <Stack direction="row" useFlexGap spacing={2} sx={{ flexWrap: "wrap" }}>
              {limits.map((key) => (
                <TextField
                  key={key}
                  label={t(`exceptions.value.${key}`)}
                  width={key === "time_limit_seconds" || key === "attempts" ? "number" : "medium"}
                  type={key === "time_limit_seconds" || key === "attempts" ? "number" : "datetime-local"}
                  value={asked.written[key]}
                  error={problems[key]}
                  onChange={(event) => {
                    forget(key);
                    setAsked({ ...asked, written: { ...asked.written, [key]: event.target.value } });
                  }}
                />
              ))}
            </Stack>
            <TextField label={t("exceptions.reason")} hint={t("exceptions.reason.hint")} multiline minRows={2} value={asked.reason} onChange={(event) => setAsked({ ...asked, reason: event.target.value })} />
          </>
        ) : null}
      </FormDialog>
    </SectionCard>
  );
}
