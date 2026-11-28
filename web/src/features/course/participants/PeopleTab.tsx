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
 * The participants of a course: found by name and kept by status, each with the way it came in and its period; one is
 * changed or taken out, those chosen are suspended, activated or taken out together, and people are enrolled by hand.
 */

import Box from "@mui/material/Box";
import Checkbox from "@mui/material/Checkbox";
import Dialog from "@mui/material/Dialog";
import DialogActions from "@mui/material/DialogActions";
import DialogContent from "@mui/material/DialogContent";
import DialogTitle from "@mui/material/DialogTitle";
import FormControlLabel from "@mui/material/FormControlLabel";
import Stack from "@mui/material/Stack";
import Switch from "@mui/material/Switch";
import Table from "@mui/material/Table";
import TableBody from "@mui/material/TableBody";
import TableCell from "@mui/material/TableCell";
import TableHead from "@mui/material/TableHead";
import TableRow from "@mui/material/TableRow";
import Typography from "@mui/material/Typography";
import { useRouter } from "next/navigation";
import { useMemo, useState } from "react";

import { Button, ConfirmDialog, PillSelect, StatusBadge, TextField, useToast } from "@kampus/ui";

import { browserApi } from "../../../api/browser";
import { useI18n } from "../../../i18n/I18nProvider";
import { EnrolDialog } from "./EnrolDialog";
import type { InstanceView, ParticipantView } from "./types";

/** A day as a field of a date takes it. */
const day = (iso: string | null) => (iso ? iso.slice(0, 10) : "");

/** `<PeopleTab campus={campus} participants={list} instances={instances} />` */
export function PeopleTab({ campus, participants, instances }: { readonly campus: string; readonly participants: readonly ParticipantView[]; readonly instances: readonly InstanceView[] }) {
  const { t, day: when } = useI18n();
  const router = useRouter();
  const toast = useToast();
  const [query, setQuery] = useState("");
  const [status, setStatus] = useState("all");
  const [chosen, setChosen] = useState<ReadonlySet<string>>(new Set());
  const [enrolling, setEnrolling] = useState(false);
  const [editing, setEditing] = useState<ParticipantView | null>(null);
  const [draft, setDraft] = useState({ active: true, starts: "", ends: "" });
  const [removing, setRemoving] = useState<readonly ParticipantView[] | null>(null);
  const [busy, setBusy] = useState(false);
  const names = new Map(instances.map((i) => [i.id, i.name]));
  const shown = useMemo(() => {
    const words = query.trim().toLowerCase();
    return participants.filter((p) => (status === "all" || p.status === status) && (!words || p.name.toLowerCase().includes(words)));
  }, [participants, query, status]);
  const all = shown.length > 0 && shown.every((p) => chosen.has(p.id));

  async function each(list: readonly ParticipantView[], run: (p: ParticipantView) => Promise<unknown>, done: string) {
    setBusy(true);
    let failed = 0;
    for (const participant of list) {
      try {
        await run(participant);
      } catch {
        failed += 1;
      }
    }
    setBusy(false);
    setChosen(new Set());
    toast(failed ? t("participants.partial", { n: failed }) : done, failed ? "danger" : "success");
    router.refresh();
  }

  const setStatusOf = (to: "active" | "suspended") => (p: ParticipantView) =>
    browserApi(`/enrol/enrolments/${p.id}`, { method: "PUT", headers: { "If-Match": `"${p.version}"` }, body: { status: to, starts_at: p.starts_at, ends_at: p.ends_at, reason: null } });
  const remove = (p: ParticipantView) => browserApi(`/enrol/enrolments/${p.id}`, { method: "DELETE", headers: { "If-Match": `"${p.version}"` } });
  const picked = participants.filter((p) => chosen.has(p.id));

  return (
    <Stack spacing={2}>
      <Stack direction={{ xs: "column", md: "row" }} spacing={1.5} sx={{ alignItems: { md: "flex-end" } }}>
        <TextField label={t("participants.search")} type="search" width="medium" value={query} onChange={(event) => setQuery(event.target.value)} />
        <PillSelect label={t("participants.status")} icon="filter_list" value={status} onChange={setStatus} options={[{ value: "all", label: t("participants.status.all") }, { value: "active", label: t("participants.status.active") }, { value: "suspended", label: t("participants.status.suspended") }]} />
        <Box sx={{ flex: 1 }} />
        <Button variant="filled" icon="person_add" onClick={() => setEnrolling(true)}>
          {t("participants.enrol")}
        </Button>
      </Stack>
      {chosen.size ? (
        <Stack direction="row" spacing={1} role="toolbar" aria-label={t("participants.bulk")} sx={{ alignItems: "center", flexWrap: "wrap", gap: 1, px: 2, py: 1, borderRadius: 3, bgcolor: "color-mix(in srgb, var(--k-palette-primary-main) 8%, transparent)" }}>
          <Typography variant="body2" sx={{ fontWeight: 600, mr: 1 }}>
            {t("participants.chosen", { n: chosen.size })}
          </Typography>
          <Button variant="tonal" icon="pause_circle" busy={busy} onClick={() => void each(picked, setStatusOf("suspended"), t("participants.suspended", { n: picked.length }))}>
            {t("participants.suspend")}
          </Button>
          <Button variant="tonal" icon="play_circle" busy={busy} onClick={() => void each(picked, setStatusOf("active"), t("participants.activated", { n: picked.length }))}>
            {t("participants.activate")}
          </Button>
          <Button variant="tonal" tone="danger" icon="person_remove" busy={busy} onClick={() => setRemoving(picked)}>
            {t("participants.remove")}
          </Button>
          <Box sx={{ flex: 1 }} />
          <Button variant="text" onClick={() => setChosen(new Set())}>
            {t("admin.people.unchoose")}
          </Button>
        </Stack>
      ) : null}
      <Box sx={{ border: 1, borderColor: "divider", borderRadius: 3, overflowX: "auto", bgcolor: "background.paper" }}>
        <Table size="small" aria-label={t("participants.title")}>
          <TableHead>
            <TableRow>
              <TableCell padding="checkbox">
                <Checkbox checked={all} indeterminate={chosen.size > 0 && !all} disabled={!shown.length} onChange={() => setChosen(all ? new Set() : new Set(shown.map((p) => p.id)))} slotProps={{ input: { "aria-label": t("participants.choose.all") } }} />
              </TableCell>
              <TableCell>{t("participants.person")}</TableCell>
              <TableCell>{t("participants.through")}</TableCell>
              <TableCell>{t("participants.status")}</TableCell>
              <TableCell sx={{ display: { xs: "none", md: "table-cell" } }}>{t("participants.period")}</TableCell>
              <TableCell align="right">{t("participants.actions")}</TableCell>
            </TableRow>
          </TableHead>
          <TableBody>
            {shown.map((p) => (
              <TableRow key={p.id} hover selected={chosen.has(p.id)}>
                <TableCell padding="checkbox">
                  <Checkbox
                    checked={chosen.has(p.id)}
                    onChange={() =>
                      setChosen((current) => {
                        const next = new Set(current);
                        if (next.has(p.id)) next.delete(p.id);
                        else next.add(p.id);
                        return next;
                      })
                    }
                    slotProps={{ input: { "aria-label": t("participants.choose.one", { name: p.name }) } }}
                  />
                </TableCell>
                <TableCell>
                  <Typography variant="body2" sx={{ fontWeight: 600 }}>
                    {p.name}
                  </Typography>
                </TableCell>
                <TableCell>{names.get(p.instance) ?? ""}</TableCell>
                <TableCell>
                  <StatusBadge label={t(`participants.status.${p.status}`)} tone={p.status === "active" ? "success" : "neutral"} />
                </TableCell>
                <TableCell sx={{ display: { xs: "none", md: "table-cell" } }}>
                  <Typography variant="body2" color="text.secondary" suppressHydrationWarning>
                    {p.ends_at ? t("participants.period.until", { from: when(p.starts_at), to: when(p.ends_at) }) : t("participants.period.from", { from: when(p.starts_at) })}
                  </Typography>
                </TableCell>
                <TableCell align="right">
                  <Button
                    variant="text"
                    size="small"
                    icon="edit"
                    aria-label={t("participants.edit.of", { name: p.name })}
                    onClick={() => {
                      setDraft({ active: p.status === "active", starts: day(p.starts_at), ends: day(p.ends_at) });
                      setEditing(p);
                    }}
                  >
                    {t("participants.edit")}
                  </Button>
                </TableCell>
              </TableRow>
            ))}
            {shown.length === 0 ? (
              <TableRow>
                <TableCell colSpan={6}>
                  <Typography color="text.secondary" sx={{ py: 3, textAlign: "center" }}>
                    {participants.length ? t("participants.none.found") : t("participants.none")}
                  </Typography>
                </TableCell>
              </TableRow>
            ) : null}
          </TableBody>
        </Table>
      </Box>
      <EnrolDialog
        campus={campus}
        instances={instances.filter((i) => i.method === "manual")}
        open={enrolling}
        onClose={() => setEnrolling(false)}
        onDone={() => {
          setEnrolling(false);
          router.refresh();
        }}
      />
      <Dialog open={editing !== null} onClose={() => !busy && setEditing(null)} fullWidth maxWidth="xs">
        <DialogTitle>{editing ? t("participants.edit.title", { name: editing.name }) : ""}</DialogTitle>
        <DialogContent>
          <Stack spacing={2} sx={{ pt: 1 }}>
            <FormControlLabel control={<Switch checked={draft.active} onChange={(event) => setDraft({ ...draft, active: event.target.checked })} />} label={t("participants.edit.active")} />
            <TextField label={t("participants.edit.starts")} type="date" width="short" value={draft.starts} onChange={(event) => setDraft({ ...draft, starts: event.target.value })} />
            <TextField label={t("participants.edit.ends")} hint={t("participants.enrol.until.hint")} type="date" width="short" value={draft.ends} onChange={(event) => setDraft({ ...draft, ends: event.target.value })} />
          </Stack>
        </DialogContent>
        <DialogActions>
          <Button variant="text" tone="danger" icon="person_remove" disabled={busy} onClick={() => editing && setRemoving([editing])}>
            {t("participants.remove")}
          </Button>
          <Box sx={{ flex: 1 }} />
          <Button variant="text" disabled={busy} onClick={() => setEditing(null)}>
            {t("changes.discard")}
          </Button>
          <Button
            variant="filled"
            icon="check"
            busy={busy}
            disabled={!draft.starts}
            onClick={() => {
              const p = editing;
              if (!p) return;
              setEditing(null);
              void each(
                [p],
                () => browserApi(`/enrol/enrolments/${p.id}`, { method: "PUT", headers: { "If-Match": `"${p.version}"` }, body: { status: draft.active ? "active" : "suspended", starts_at: new Date(`${draft.starts}T00:00:00Z`).toISOString(), ends_at: draft.ends ? new Date(`${draft.ends}T23:59:59Z`).toISOString() : null, reason: null } }),
                t("participants.saved"),
              );
            }}
          >
            {t("participants.save")}
          </Button>
        </DialogActions>
      </Dialog>
      <ConfirmDialog
        open={removing !== null}
        title={t("participants.remove.title", { n: removing?.length ?? 0 })}
        confirmLabel={t("participants.remove")}
        cancelLabel={t("changes.discard")}
        tone="danger"
        busy={busy}
        onConfirm={() => {
          const list = removing ?? [];
          setRemoving(null);
          setEditing(null);
          void each(list, remove, t("participants.removed", { n: list.length }));
        }}
        onClose={() => setRemoving(null)}
      >
        {t("participants.remove.lead")}
      </ConfirmDialog>
    </Stack>
  );
}
