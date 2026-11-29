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

import Box from "@mui/material/Box";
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
import { useRouter } from "next/navigation";
import { useMemo, useState } from "react";

import { Button, RowList, Row, SelectField, StatusBadge, TextField, useToast } from "@kampus/ui";

import { browserApi } from "../../../api/browser";
import { ApiError } from "../../../api/problem";
import { useI18n } from "../../../i18n/I18nProvider";
import { describe, KIND_ICONS } from "./criteria";
import { LOOKS, StateCell } from "./StateCell";
import type { ModuleView, Names, ProgressRow, StateCode } from "./types";

/** Text read out but not shown. */
const UNSEEN = { position: "absolute", inlineSize: 1, blockSize: 1, overflow: "hidden", clipPath: "inset(50%)", whiteSpace: "nowrap" } as const;

/** Which people the report shows. */
type Filter = "all" | "completed" | "in_progress";

/** The props of `ProgressReport`. */
export interface ProgressReportProps {
  readonly rows: readonly ProgressRow[];
  /** The course modules that count towards progress, in the order of the course. */
  readonly modules: readonly ModuleView[];
  /** The names of the people by account. */
  readonly people: Readonly<Record<string, string>>;
  readonly names: Names;
  /** Whether the reader decides states, and so is offered decisions. */
  readonly decides: boolean;
  /** The criteria that ask for an approval the reader may give, offered to approve. */
  readonly approves: readonly string[];
  /** Whether more people are followed than the report could read at once. */
  readonly truncated: boolean;
}

/** `<ProgressReport rows={rows} modules={modules} people={people} names={names} decides approves={[]} truncated={false} />` */
export function ProgressReport({ rows, modules, people, names, decides, approves, truncated }: ProgressReportProps) {
  const { t, day, calendarDay, number } = useI18n();
  const router = useRouter();
  const toast = useToast();
  const [query, setQuery] = useState("");
  const [filter, setFilter] = useState<Filter>("all");
  const [deciding, setDeciding] = useState<{ readonly account: string; readonly module: ModuleView; readonly state: StateCode } | null>(null);
  const [reason, setReason] = useState("");
  const [person, setPerson] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const nameOf = (account: string) => people[account] ?? t("tracking.unknown");
  const shown = useMemo(() => {
    const words = query.trim().toLowerCase();
    return rows.filter((r) => (filter === "all" || r.state === filter) && (!words || (people[r.account] ?? "").toLowerCase().includes(words)));
  }, [rows, query, filter, people]);
  const completed = rows.filter((r) => r.state === "completed").length;
  const open = rows.find((r) => r.account === person) ?? null;

  async function act(run: () => Promise<unknown>, done: string): Promise<boolean> {
    setBusy(true);
    try {
      await run();
      router.refresh();
      toast(done, "success");
      return true;
    } catch (error) {
      toast(error instanceof ApiError && error.code === "progress.role_required" ? t("tracking.approve.role") : error instanceof ApiError && error.status === 403 ? t("tracking.denied") : t("error.generic"), "danger");
      return false;
    } finally {
      setBusy(false);
    }
  }

  return (
    <Stack spacing={2}>
      <Stack direction={{ xs: "column", sm: "row" }} spacing={1.5} sx={{ alignItems: { sm: "flex-end" } }}>
        <TextField label={t("tracking.search")} type="search" width="medium" value={query} onChange={(event) => setQuery(event.target.value)} />
        <SelectField
          label={t("tracking.filter")}
          width="medium"
          value={filter}
          onChange={(value) => setFilter(value as Filter)}
          options={[
            { value: "all", label: t("tracking.filter.all") },
            { value: "completed", label: t("tracking.filter.completed") },
            { value: "in_progress", label: t("tracking.filter.in_progress") },
          ]}
        />
        <Typography variant="body2" color="text.secondary" sx={{ pb: { sm: 1 } }}>
          {t("tracking.summary", { n: rows.length, done: completed, total: rows.length })}
        </Typography>
      </Stack>
      {truncated && rows.length ? (
        <Typography variant="body2" role="status" sx={{ color: "warning.main" }}>
          {t("tracking.truncated", { n: rows.length })}
        </Typography>
      ) : null}
      <Box sx={{ border: 1, borderColor: "divider", borderRadius: 3, overflow: "auto", maxBlockSize: "70vh", bgcolor: "background.paper" }}>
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
            {shown.map((row) => {
              const name = nameOf(row.account);
              const met = row.criteria.filter((c) => c.met).length;
              return (
                <TableRow key={row.account} hover>
                  <TableCell component="th" scope="row" sx={{ position: "sticky", insetInlineStart: 0, zIndex: 1, bgcolor: "background.paper", fontWeight: 600 }}>
                    {name}
                  </TableCell>
                  <TableCell>
                    <ButtonBase onClick={() => setPerson(row.account)} aria-haspopup="dialog" sx={{ borderRadius: 1, px: 0.5, py: 0.25, gap: 1, "&:hover": { bgcolor: "action.hover" }, "&:focus-visible": { outline: 2, outlineStyle: "solid", outlineColor: "primary.main" } }}>
                      <StatusBadge tone={row.state === "completed" ? "success" : "neutral"} label={t(`tracking.state.${row.state}`)} />
                      {row.criteria.length ? (
                        <Typography variant="caption" color="text.secondary">
                          {t("tracking.met", { n: row.criteria.length, met, total: row.criteria.length })}
                        </Typography>
                      ) : null}
                      <Box component="span" sx={UNSEEN}>
                        {t("tracking.open", { name })}
                      </Box>
                    </ButtonBase>
                  </TableCell>
                  {modules.map((module) => (
                    <TableCell key={module.id} align="center">
                      <StateCell
                        state={row.states.find((s) => s.course_module === module.id)}
                        name={name}
                        module={module.title}
                        decides={decides}
                        onDecide={(state) => {
                          setReason("");
                          setDeciding({ account: row.account, module, state });
                        }}
                        onClear={() => void act(() => browserApi(`/progress/course-modules/${module.id}/exceptions/${row.account}`, { method: "DELETE" }), t("tracking.decide.cleared"))}
                      />
                    </TableCell>
                  ))}
                </TableRow>
              );
            })}
            {shown.length === 0 ? (
              <TableRow>
                <TableCell colSpan={modules.length + 2}>
                  <Typography color="text.secondary" sx={{ py: 3, textAlign: "center" }}>
                    {rows.length ? t("tracking.none.found") : truncated ? t("tracking.unread") : t("tracking.none")}
                  </Typography>
                </TableCell>
              </TableRow>
            ) : null}
          </TableBody>
        </Table>
      </Box>
      {modules.length === 0 && rows.length ? (
        <Typography variant="body2" color="text.secondary">
          {t("tracking.no.modules")}
        </Typography>
      ) : null}
      <Dialog open={deciding !== null} onClose={() => !busy && setDeciding(null)} fullWidth maxWidth="xs">
        <DialogTitle>{t("tracking.decide.title")}</DialogTitle>
        <DialogContent>
          <Stack spacing={2} sx={{ pt: 1 }}>
            <Typography variant="body2" color="text.secondary">
              {deciding ? t("tracking.decide.lead", { name: nameOf(deciding.account), module: deciding.module.title }) : null}
            </Typography>
            <SelectField
              label={t("tracking.decide.state")}
              value={deciding?.state ?? "done"}
              onChange={(value) => deciding && setDeciding({ ...deciding, state: value as StateCode })}
              options={(Object.keys(LOOKS) as StateCode[]).map((value) => ({ value, label: t(`state.${value}`) }))}
            />
            <TextField label={t("tracking.decide.reason")} hint={t("tracking.decide.reason.hint")} multiline minRows={2} required value={reason} onChange={(event) => setReason(event.target.value)} />
          </Stack>
        </DialogContent>
        <DialogActions>
          <Button variant="text" disabled={busy} onClick={() => setDeciding(null)}>
            {t("changes.discard")}
          </Button>
          <Button
            variant="filled"
            icon="check"
            busy={busy}
            disabled={!reason.trim()}
            onClick={() =>
              deciding &&
              void act(() => browserApi(`/progress/course-modules/${deciding.module.id}/exceptions/${deciding.account}`, { method: "PUT", body: { state: deciding.state, reason: reason.trim() } }), t("tracking.decide.saved")).then((ok) => ok && setDeciding(null))
            }
          >
            {t("tracking.decide.save")}
          </Button>
        </DialogActions>
      </Dialog>
      <Dialog open={open !== null} onClose={() => setPerson(null)} fullWidth maxWidth="sm">
        <DialogTitle>{open ? nameOf(open.account) : null}</DialogTitle>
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
                <RowList label={t("tracking.criteria.of", { name: nameOf(open.account) })}>
                  {open.criteria.map((criterion) => (
                    <Row
                      key={criterion.id}
                      icon={criterion.hidden ? "visibility_off" : criterion.met ? "check_circle" : KIND_ICONS[criterion.kind]}
                      tone={criterion.met ? "success" : undefined}
                      title={describe(criterion, names, { t, calendarDay, number })}
                      meta={criterion.hidden ? t("tracking.criterion.hidden") : criterion.met ? t("tracking.criterion.met") : t("tracking.criterion.unmet")}
                      actions={
                        criterion.kind === "role_approval" && !criterion.met && approves.includes(criterion.id) ? (
                          <Button variant="outlined" icon="how_to_reg" busy={busy} onClick={() => void act(() => browserApi(`/progress/criteria/${criterion.id}/approvals/${open.account}`, { method: "PUT" }), t("tracking.approve.done"))}>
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
            {t("grades.close")}
          </Button>
        </DialogActions>
      </Dialog>
    </Stack>
  );
}
