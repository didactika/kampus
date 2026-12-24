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
 * The progress report of a course: a person per row with where they stand in the course, a course module that counts
 * towards progress per column; a teacher decides the state of a person in a course module with a reason, removes the
 * decision, and opens a person to see each criterion of the course and approve the ones that ask for it. Only what the
 * reader may do is offered, and a criterion that rests on a grade the reader does not see is told as such.
 */

import ButtonBase from "@mui/material/ButtonBase";
import Dialog from "@mui/material/Dialog";
import DialogActions from "@mui/material/DialogActions";
import DialogContent from "@mui/material/DialogContent";
import DialogTitle from "@mui/material/DialogTitle";
import Stack from "@mui/material/Stack";
import Table from "@mui/material/Table";
import TableBody from "@mui/material/TableBody";
import TableCell from "@mui/material/TableCell";
import TableHead from "@mui/material/TableHead";
import TableRow from "@mui/material/TableRow";
import Typography from "@mui/material/Typography";
import { useState } from "react";

import { Button, PillSelect, Row, RowList, ScrollRegion, SelectField, StatusBadge, TextField, VisuallyHidden } from "@kampus/ui";

import { browserApi } from "../../../api/browser";
import { useI18n } from "../../../i18n/I18nProvider";
import { useAddress } from "../../lists/useAddress";
import { type Served, usePagedRead } from "../../lists/usePagedRead";
import { Failure } from "../../shell/Failure";
import { FormDialog } from "../../shell/FormDialog";
import { useAction } from "../../shell/useAction";
import { useSettled } from "../../shell/useRead";
import { FOLLOWED, progressAddress } from "../reports";
import { WhoSelect } from "../WhoSelect";
import { describe, KIND_ICONS } from "./criteria";
import { LOOKS, StateCell } from "./StateCell";
import type { ModuleView, Names, ProgressPage, ProgressRow, StateCode } from "./types";

/** The props of `ProgressReport`. */
export interface ProgressReportProps {
  readonly course: string;
  /** The first page of the people the address asks for, and where the server read it. */
  readonly people: Served<ProgressPage>;
  /** How many people take part in the course, and how many of them completed it. */
  readonly standing: { readonly total: number; readonly completed: number };
  /** The course modules that count towards progress, in the order of the course. */
  readonly modules: readonly ModuleView[];
  readonly names: Names;
  /** Whether the reader decides states, and so is offered decisions. */
  readonly decides: boolean;
  /** The criteria that ask for an approval the reader may give, offered to approve. */
  readonly approves: readonly string[];
}

/** `<ProgressReport course={id} people={{ address, page }} standing={standing} modules={modules} names={names} decides approves={[]} />` */
export function ProgressReport({ course, people, standing, modules, names, decides, approves }: ProgressReportProps) {
  const { t, day, calendarDay, number } = useI18n();
  const { busy, run } = useAction({ refresh: true, words: { "progress.role_required": t("tracking.approve.role"), "403": t("tracking.denied") } });
  const [asked, ask] = useAddress(FOLLOWED);
  const { page, reading, failure, again, pager } = usePagedRead(progressAddress(course, { ...asked, q: useSettled(asked.q) }), people);
  const [deciding, setDeciding] = useState<{ readonly person: ProgressRow; readonly module: ModuleView; readonly state: StateCode } | null>(null);
  const [reason, setReason] = useState("");
  const [person, setPerson] = useState<string | null>(null);
  const open = page.rows.find((r) => r.account === person) ?? null;

  return (
    <Stack spacing={2}>
      <Stack direction={{ xs: "column", sm: "row" }} spacing={1.5} sx={{ alignItems: { sm: "flex-end" }, flexWrap: "wrap" }}>
        <TextField label={t("tracking.search")} type="search" width="medium" value={asked.q} onChange={(event) => ask({ q: event.target.value })} />
        <WhoSelect value={asked.who} onChange={(who) => ask({ who })} />
        <PillSelect
          label={t("tracking.filter")}
          icon="task_alt"
          value={asked.state}
          onChange={(value) => ask({ state: value })}
          options={[
            { value: "all", label: t("tracking.filter.all") },
            { value: "completed", label: t("tracking.filter.completed") },
            { value: "in_progress", label: t("tracking.filter.in_progress") },
          ]}
        />
        <Typography variant="body2" color="text.secondary" sx={{ pb: { sm: 1 } }}>
          {t("tracking.summary", { n: standing.total, done: standing.completed, total: standing.total })}
        </Typography>
      </Stack>
      {failure ? <Failure error={failure as Error} onRetry={again} /> : null}
      <ScrollRegion framed tall label={t("tracking.report")} busy={reading}>
        <Table size="small" stickyHeader aria-label={t("tracking.report")}>
          <TableHead>
            <TableRow>
              <TableCell sx={{ position: "sticky", insetInlineStart: 0, zIndex: 3, bgcolor: "background.paper", minInlineSize: 200 }}>{t("tracking.person")}</TableCell>
              <TableCell sx={{ minInlineSize: 150 }}>{t("tracking.course")}</TableCell>
              {modules.map((module) => (
                <TableCell key={module.id} align="center" sx={{ minInlineSize: 96, maxInlineSize: 160 }}>
                  <Typography variant="caption" sx={{ display: "block", fontWeight: 600, lineHeight: 1.3 }}>
                    {module.title}
                  </Typography>
                  <Typography variant="caption" color="text.secondary" sx={{ display: "block", lineHeight: 1.2 }}>
                    {module.section}
                  </Typography>
                </TableCell>
              ))}
            </TableRow>
          </TableHead>
          <TableBody>
            {page.rows.map((row) => {
              const { name } = row;
              const met = row.criteria.filter((c) => c.met).length;
              const states = new Map(row.states.map((s) => [s.course_module, s]));
              return (
                <TableRow key={row.account} hover sx={{ opacity: row.active ? 1 : 0.6 }}>
                  <TableCell component="th" scope="row" sx={{ position: "sticky", insetInlineStart: 0, zIndex: 1, bgcolor: "background.paper", fontWeight: 600 }}>
                    {name}
                  </TableCell>
                  <TableCell>
                    <ButtonBase onClick={() => setPerson(row.account)} aria-haspopup="dialog" sx={{ borderRadius: "var(--k-shape-small)", px: 0.5, py: 0.25, gap: 1, "&:hover": { bgcolor: "action.hover" }, "&:focus-visible": { outline: 2, outlineStyle: "solid", outlineColor: "primary.main" } }}>
                      <StatusBadge tone={row.state === "completed" ? "success" : "neutral"} label={t(`tracking.state.${row.state}`)} />
                      {row.criteria.length ? (
                        <Typography variant="caption" color="text.secondary">
                          {t("tracking.met", { n: row.criteria.length, met, total: row.criteria.length })}
                        </Typography>
                      ) : null}
                      <VisuallyHidden>
                        {t("tracking.open", { name })}
                      </VisuallyHidden>
                    </ButtonBase>
                  </TableCell>
                  {modules.map((module) => (
                    <TableCell key={module.id} align="center">
                      <StateCell
                        state={states.get(module.id)}
                        name={name}
                        module={module.title}
                        decides={decides}
                        onDecide={(state) => {
                          setReason("");
                          setDeciding({ person: row, module, state });
                        }}
                        onClear={() => void run(() => browserApi(`/progress/course-modules/${module.id}/exceptions/${row.account}`, { method: "DELETE" }), { done: t("tracking.decide.cleared") })}
                      />
                    </TableCell>
                  ))}
                </TableRow>
              );
            })}
            {page.rows.length === 0 ? (
              <TableRow>
                <TableCell colSpan={modules.length + 2}>
                  <Typography color="text.secondary" sx={{ py: 3, textAlign: "center" }}>
                    {standing.total || asked.q.trim() ? t("tracking.none.found") : t("tracking.none")}
                  </Typography>
                </TableCell>
              </TableRow>
            ) : null}
          </TableBody>
        </Table>
      </ScrollRegion>
      {pager}
      {modules.length === 0 && page.rows.length ? (
        <Typography variant="body2" color="text.secondary">
          {t("tracking.no.modules")}
        </Typography>
      ) : null}
      <FormDialog
        open={deciding !== null}
        title={t("tracking.decide.title")}
        lead={deciding ? t("tracking.decide.lead", { name: deciding.person.name, module: deciding.module.title }) : null}
        submit={t("tracking.decide.save")}
        busy={busy}
        maxWidth="xs"
        ready={Boolean(reason.trim())}
        onSubmit={() =>
          deciding &&
          void run(
            async () => {
              await browserApi(`/progress/course-modules/${deciding.module.id}/exceptions/${deciding.person.account}`, { method: "PUT", body: { state: deciding.state, reason: reason.trim() } });
              setDeciding(null);
            },
            { done: t("tracking.decide.saved") },
          )
        }
        onClose={() => setDeciding(null)}
      >
        <SelectField
          label={t("tracking.decide.state")}
          value={deciding?.state ?? "done"}
          onChange={(value) => deciding && setDeciding({ ...deciding, state: value as StateCode })}
          options={(Object.keys(LOOKS) as StateCode[]).map((value) => ({ value, label: t(`state.${value}`) }))}
        />
        <TextField label={t("tracking.decide.reason")} hint={t("tracking.decide.reason.hint")} multiline minRows={2} required value={reason} onChange={(event) => setReason(event.target.value)} />
      </FormDialog>
      <Dialog open={open !== null} onClose={() => setPerson(null)} fullWidth maxWidth="sm">
        <DialogTitle>{open?.name}</DialogTitle>
        <DialogContent>
          {open ? (
            <Stack spacing={2}>
              <Stack direction="row" spacing={1} sx={{ alignItems: "center" }}>
                <StatusBadge tone={open.state === "completed" ? "success" : "neutral"} label={t(`tracking.state.${open.state}`)} />
                {open.completed_at ? (
                  <Typography variant="body2" color="text.secondary" suppressHydrationWarning>
                    {t("tracking.completed.on", { date: day(open.completed_at) })}
                  </Typography>
                ) : null}
              </Stack>
              {open.criteria.length ? (
                <RowList label={t("tracking.criteria.of", { name: open.name })}>
                  {open.criteria.map((criterion) => (
                    <Row
                      key={criterion.id}
                      icon={criterion.hidden ? "visibility_off" : criterion.met ? "check_circle" : KIND_ICONS[criterion.kind]}
                      tone={criterion.met ? "success" : undefined}
                      title={describe(criterion, names, { t, calendarDay, number })}
                      meta={criterion.hidden ? t("tracking.criterion.hidden") : criterion.met ? t("tracking.criterion.met") : t("tracking.criterion.unmet")}
                      actions={
                        criterion.kind === "role_approval" && !criterion.met && approves.includes(criterion.id) ? (
                          <Button variant="outlined" icon="how_to_reg" busy={busy} onClick={() => void run(() => browserApi(`/progress/criteria/${criterion.id}/approvals/${open.account}`, { method: "PUT" }), { done: t("tracking.approve.done") })}>
                            {t("tracking.approve")}
                          </Button>
                        ) : null
                      }
                    />
                  ))}
                </RowList>
              ) : (
                <Typography color="text.secondary">{t("tracking.criteria.none")}</Typography>
              )}
            </Stack>
          ) : null}
        </DialogContent>
        <DialogActions>
          <Button variant="filled" onClick={() => setPerson(null)}>
            {t("action.close")}
          </Button>
        </DialogActions>
      </Dialog>
    </Stack>
  );
}
