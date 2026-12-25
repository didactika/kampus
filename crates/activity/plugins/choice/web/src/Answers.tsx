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
// @package   kampus-activity-choice
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

"use client";

/**
 * Who chose what, by name and a page at a time: found by their name, their group, whether they chose or what. Whoever may
 * chooses for the people marked, or takes away what they chose, and everything is taken to a file.
 */

import Checkbox from "@mui/material/Checkbox";
import FormControlLabel from "@mui/material/FormControlLabel";
import FormGroup from "@mui/material/FormGroup";
import Radio from "@mui/material/Radio";
import RadioGroup from "@mui/material/RadioGroup";
import Stack from "@mui/material/Stack";
import Table from "@mui/material/Table";
import TableBody from "@mui/material/TableBody";
import TableCell from "@mui/material/TableCell";
import TableHead from "@mui/material/TableHead";
import TableRow from "@mui/material/TableRow";
import Typography from "@mui/material/Typography";
import { useState } from "react";

import { Button, ConfirmDialog, ListToolbar, ScrollRegion, SelectField, SelectionBar, StatusBadge } from "@kampus/ui";
import { browserApi, Failure, FormDialog, type Served, useAction, useAddress, useI18n, usePagedRead } from "@kampus/web/host/client";

import { type Answerer, type Answerers, answersAddress, type Choice, EVERYBODY } from "./choice";

/** The props of `Answers`. */
export interface AnswersProps {
  readonly module: string;
  readonly choice: Choice;
  /** The first page of the people the address asks for. */
  readonly people: Served<Answerers>;
  /** The groups of the course. */
  readonly groups: readonly { readonly id: string; readonly name: string }[];
}

/** `<Answers module={id} choice={choice} people={{ address, page }} groups={groups} />` */
export function Answers({ module, choice, people, groups }: AnswersProps) {
  const { t, date } = useI18n();
  const [asked, ask] = useAddress(EVERYBODY);
  const { page, reading, failure, again, pager } = usePagedRead(answersAddress(module, asked), people);
  const { busy, run } = useAction({
    refresh: true,
    words: {
      "activity_choice.option_full": t("activity_choice.failed.places"),
      "activity_choice.options_changed": t("activity_choice.failed.changed"),
      "activity_choice.option_unknown": t("activity_choice.failed.changed"),
      "activity_choice.person_cannot_answer": t("activity_choice.failed.people"),
    },
  });
  const [chosen, setChosen] = useState<ReadonlySet<string>>(new Set());
  const [doing, setDoing] = useState<"choose" | "remove" | null>(null);
  const [marked, setMarked] = useState<readonly string[]>([]);
  const { manages, several } = choice;
  // Only who shows may be chosen, so nothing is changed out of sight.
  const picked = page.items.filter((one) => chosen.has(one.account));
  const all = picked.length > 0 && picked.length === page.items.length;
  const turn = (one: Answerer) =>
    setChosen((now) => {
      const next = new Set(now);
      if (!next.delete(one.account)) next.add(one.account);
      return next;
    });
  const mark = (id: string) => setMarked((now) => (!several ? [id] : now.includes(id) ? now.filter((one) => one !== id) : [...now, id]));
  const send = async (options: readonly string[], done: string) => {
    const body = { accounts: picked.map((one) => one.account), options };
    if (!(await run(() => browserApi(`/activity_choice/choices/${module}/people/answers`, { method: "PUT", body }), { done }))) return;
    setDoing(null);
    setChosen(new Set());
  };

  return (
    <Stack spacing={2}>
      <ListToolbar
        search={asked.q}
        onSearch={(q) => ask({ q })}
        searchLabel={t("activity_choice.search")}
        filtersLabel={t("activity_choice.filters")}
        resetLabel={t("activity_choice.filters.reset")}
        activeFilters={Number(asked.show !== EVERYBODY.show) + Number(asked.group !== EVERYBODY.group)}
        onReset={() => ask({ show: EVERYBODY.show, group: EVERYBODY.group })}
        filters={
          <>
            <SelectField
              label={t("activity_choice.chosen")}
              value={asked.show}
              onChange={(show) => ask({ show })}
              options={[
                ...(["all", "answered", "missing"] as const).map((value) => ({ value, label: t(`activity_choice.show.${value}`) })),
                ...choice.options.map((option) => ({ value: option.id, label: option.text })),
              ]}
            />
            {groups.length ? <SelectField label={t("activity_choice.group")} value={asked.group} onChange={(group) => ask({ group })} options={[{ value: "", label: t("activity_choice.group.all") }, ...groups.map((group) => ({ value: group.id, label: group.name }))]} /> : null}
          </>
        }
        view={
          <Typography variant="body2" color="text.secondary">
            {t("activity_choice.standing", { n: page.expected, done: page.answered, total: page.expected })}
          </Typography>
        }
        actions={
          <Button variant="outlined" icon="download" href={`/api/v1/activity_choice/choices/${module}/export`} disabled={page.answered === 0}>
            {t("activity_choice.export")}
          </Button>
        }
      />
      {manages ? (
        <SelectionBar count={picked.length} label={t("activity_choice.bulk")} message={t("activity_choice.picked", { n: picked.length })} clearLabel={t("activity_choice.unpick")} onClear={() => setChosen(new Set())}>
          <Button
            variant="tonal"
            icon="how_to_vote"
            busy={busy}
            onClick={() => {
              setMarked([]);
              setDoing("choose");
            }}
          >
            {t("activity_choice.for")}
          </Button>
          {picked.some((one) => one.options.length) ? (
            <Button variant="tonal" tone="danger" icon="delete" busy={busy} onClick={() => setDoing("remove")}>
              {t("activity_choice.remove")}
            </Button>
          ) : null}
        </SelectionBar>
      ) : null}
      {failure ? <Failure error={failure as Error} onRetry={again} /> : null}
      <ScrollRegion framed label={t("activity_choice.answers")} busy={reading}>
        <Table size="small" aria-label={t("activity_choice.answers")}>
          <TableHead>
            <TableRow>
              {manages ? (
                <TableCell padding="checkbox">
                  <Checkbox checked={all} indeterminate={picked.length > 0 && !all} disabled={!page.items.length} onChange={() => setChosen(new Set(all ? [] : page.items.map((one) => one.account)))} slotProps={{ input: { "aria-label": t("activity_choice.pick.all") } }} />
                </TableCell>
              ) : null}
              <TableCell>{t("activity_choice.person")}</TableCell>
              <TableCell>{t("activity_choice.chosen")}</TableCell>
              <TableCell sx={{ display: { xs: "none", md: "table-cell" } }}>{t("activity_choice.date")}</TableCell>
            </TableRow>
          </TableHead>
          <TableBody>
            {page.items.map((one) => (
              <TableRow key={one.account} hover selected={chosen.has(one.account)}>
                {manages ? (
                  <TableCell padding="checkbox">
                    <Checkbox checked={chosen.has(one.account)} onChange={() => turn(one)} slotProps={{ input: { "aria-label": t("activity_choice.pick", { name: one.name }) } }} />
                  </TableCell>
                ) : null}
                <TableCell component="th" scope="row">
                  <Stack direction="row" useFlexGap sx={{ flexWrap: "wrap", gap: 1, alignItems: "center" }}>
                    <Typography variant="body2" sx={{ fontWeight: 600 }}>
                      {one.name}
                    </Typography>
                    {one.active ? null : <StatusBadge tone="neutral" label={t("activity_choice.left.course")} />}
                  </Stack>
                </TableCell>
                <TableCell sx={{ overflowWrap: "anywhere" }}>
                  {one.options.length ? choice.options.filter((option) => one.options.includes(option.id)).map((option) => <div key={option.id}>{option.text}</div>) : <StatusBadge tone="neutral" label={t("activity_choice.nothing")} />}
                </TableCell>
                <TableCell sx={{ display: { xs: "none", md: "table-cell" } }}>
                  <Typography variant="body2" color="text.secondary" suppressHydrationWarning>
                    {one.answered_at ? t(one.by_other ? "activity_choice.date.other" : "activity_choice.date.own", { when: date(one.answered_at) }) : ""}
                  </Typography>
                </TableCell>
              </TableRow>
            ))}
            {page.items.length === 0 ? (
              <TableRow>
                <TableCell colSpan={manages ? 4 : 3}>
                  <Typography color="text.secondary" sx={{ py: 3, textAlign: "center" }}>
                    {t(page.expected || page.answered ? "activity_choice.none.found" : "activity_choice.none")}
                  </Typography>
                </TableCell>
              </TableRow>
            ) : null}
          </TableBody>
        </Table>
      </ScrollRegion>
      {pager}
      <FormDialog
        open={doing === "choose"}
        title={t("activity_choice.for.title", { n: picked.length })}
        lead={t("activity_choice.for.lead")}
        submit={t("activity_choice.for.submit")}
        busy={busy}
        maxWidth="xs"
        ready={marked.length > 0}
        onSubmit={() => void send(marked, t("activity_choice.for.done", { n: picked.length }))}
        onClose={() => setDoing(null)}
      >
        {several ? (
          <FormGroup aria-label={t("activity_choice.chosen")}>
            {choice.options.map((option) => (
              <FormControlLabel key={option.id} label={option.text} control={<Checkbox checked={marked.includes(option.id)} onChange={() => mark(option.id)} />} />
            ))}
          </FormGroup>
        ) : (
          <RadioGroup aria-label={t("activity_choice.chosen")} value={marked[0] ?? ""} onChange={(event) => mark(event.target.value)}>
            {choice.options.map((option) => (
              <FormControlLabel key={option.id} value={option.id} label={option.text} control={<Radio />} />
            ))}
          </RadioGroup>
        )}
      </FormDialog>
      <ConfirmDialog
        open={doing === "remove"}
        title={t("activity_choice.remove.title", { n: picked.length })}
        confirmLabel={t("activity_choice.remove")}
        cancelLabel={t("activity_choice.cancel")}
        tone="danger"
        busy={busy}
        onConfirm={() => void send([], t("activity_choice.removed", { n: picked.length }))}
        onClose={() => setDoing(null)}
      >
        {t("activity_choice.remove.lead")}
      </ConfirmDialog>
    </Stack>
  );
}
