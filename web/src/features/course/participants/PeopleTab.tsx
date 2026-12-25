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
 * The course is seen from a row with the role that row gives.
 */

import Box from "@mui/material/Box";
import Checkbox from "@mui/material/Checkbox";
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
import { useState } from "react";

import { Button, ConfirmDialog, ListToolbar, PillSelect, ScrollRegion, SelectionBar, StatusBadge, TextField, useToast, VisuallyHidden } from "@kampus/ui";

import { browserApi, versioned } from "../../../api/browser";
import { each } from "../../../api/each";
import { explain } from "../../../api/explain";
import type { ViewAsRole } from "../../../api/types";
import { useI18n } from "../../../i18n/I18nProvider";
import { dayEnd, dayInput, dayStart } from "../../../i18n/moments";
import { useAddress } from "../../lists/useAddress";
import { type Served, usePagedRead } from "../../lists/usePagedRead";
import { Failure } from "../../shell/Failure";
import { FormDialog } from "../../shell/FormDialog";
import { ItemMenu } from "../../shell/ItemMenu";
import { useRead } from "../../shell/useRead";
import { courseHome } from "../../view-as/place";
import { ViewAsDialog } from "../../view-as/LazyViewAsDialog";
import { EnrolDialog } from "./EnrolDialog";
import { lastVisits, visitAddresses } from "./last-visits";
import { EVERYONE, type InstanceView, type ParticipantView, peopleAddress, type PeoplePage } from "./types";

/** The props of `PeopleTab`. */
export interface PeopleTabProps {
  readonly campus: string;
  readonly course: { readonly id: string; readonly scope: string; readonly full_name: string };
  readonly people: Served<PeoplePage>;
  readonly instances: readonly InstanceView[];
  /** The roles the person may see the course as. */
  readonly viewable: readonly ViewAsRole[];
  /** Whether the person sees when each was last in. */
  readonly visits: boolean;
}

/** `<PeopleTab campus={campus} course={course} people={{ address, page }} instances={instances} viewable={roles} visits />` */
export function PeopleTab({ campus, course, people, instances, viewable, visits }: PeopleTabProps) {
  const { t, calendarDay: when, relative, day } = useI18n();
  const router = useRouter();
  const toast = useToast();
  const [asked, ask] = useAddress(EVERYONE);
  const { page, reading, failure, again, pager } = usePagedRead(peopleAddress(course.id, asked), people);
  const shown = page.items;
  const addresses = visits ? visitAddresses(course.id, [...new Set(shown.map((p) => p.account))]) : [];
  const { data: seen, failure: unseen } = useRead(addresses.length ? addresses.join("\n") : null, (asked) => lastVisits(asked.split("\n")));
  const [chosen, setChosen] = useState<ReadonlySet<string>>(new Set());
  const [enrolling, setEnrolling] = useState(false);
  const [editing, setEditing] = useState<ParticipantView | null>(null);
  const [draft, setDraft] = useState({ active: true, starts: "", ends: "" });
  const [removing, setRemoving] = useState<readonly ParticipantView[] | null>(null);
  const [busy, setBusy] = useState(false);
  const [viewing, setViewing] = useState<{ readonly name: string; readonly role: ViewAsRole } | null>(null);
  const names = new Map(instances.map((i) => [i.id, i.name]));
  const given = new Map(instances.flatMap((i) => viewable.filter((role) => role.id === i.role).map((role) => [i.id, role] as const)));
  // Only who shows may be chosen, so nothing is changed out of sight.
  const picked = shown.filter((p) => chosen.has(p.id));
  const all = shown.length > 0 && shown.every((p) => chosen.has(p.id));

  function lastOf(account: string): string {
    const at = seen?.at.get(account);
    return at ? relative(at) : t("participants.last.none", { date: day(seen?.since ?? "") });
  }

  function view(p: ParticipantView) {
    setViewing({ name: p.name, role: given.get(p.instance)! });
  }

  function edit(p: ParticipantView) {
    setDraft({ active: p.status === "active", starts: dayInput(p.starts_at), ends: dayInput(p.ends_at) });
    setEditing(p);
  }

  async function change(list: readonly ParticipantView[], run: (p: ParticipantView) => Promise<unknown>, done: string) {
    setBusy(true);
    const failed = await each(list, run);
    setBusy(false);
    setChosen(new Set(failed.map(({ item }) => item.id)));
    if (failed.length === 1 && list.length === 1) toast(explain(t, failed[0]!.failure) ?? t("participants.partial", { n: 1 }), "danger");
    else if (failed.length) toast(t("participants.partial", { n: failed.length }), "danger");
    else toast(done, "success");
    router.refresh();
    return failed.length === 0;
  }

  const setStatusOf = (to: "active" | "suspended") => (p: ParticipantView) =>
    browserApi(`/enrol/enrolments/${p.id}`, { method: "PUT", headers: versioned(p.version), body: { status: to, starts_at: p.starts_at, ends_at: p.ends_at, reason: null } });
  const remove = (p: ParticipantView) => browserApi(`/enrol/enrolments/${p.id}`, { method: "DELETE", headers: versioned(p.version) });

  return (
    <Stack spacing={2}>
      <ListToolbar
        search={asked.q}
        onSearch={(q) => q !== asked.q && ask({ q })}
        searchLabel={t("participants.search")}
        filtersLabel={t("catalogue.filters")}
        resetLabel={t("catalogue.reset")}
        view={<PillSelect label={t("participants.status")} icon="filter_list" value={asked.status} onChange={(value) => ask({ status: value })} options={[{ value: "all", label: t("participants.status.all") }, { value: "active", label: t("participants.status.active") }, { value: "suspended", label: t("participants.status.suspended") }]} />}
        actions={
          <Button variant="filled" icon="person_add" onClick={() => setEnrolling(true)}>
            {t("participants.enrol")}
          </Button>
        }
      />
      <SelectionBar count={picked.length} label={t("participants.bulk")} message={t("participants.chosen", { n: picked.length })} clearLabel={t("admin.people.unchoose")} onClear={() => setChosen(new Set())}>
        <Button variant="tonal" icon="pause_circle" busy={busy} onClick={() => void change(picked, setStatusOf("suspended"), t("participants.suspended", { n: picked.length }))}>
          {t("participants.suspend")}
        </Button>
        <Button variant="tonal" icon="play_circle" busy={busy} onClick={() => void change(picked, setStatusOf("active"), t("participants.activated", { n: picked.length }))}>
          {t("participants.activate")}
        </Button>
        <Button variant="tonal" tone="danger" icon="person_remove" busy={busy} onClick={() => setRemoving(picked)}>
          {t("participants.remove")}
        </Button>
      </SelectionBar>
      {failure ? <Failure error={failure as Error} onRetry={again} /> : null}
      <ScrollRegion framed label={t("participants.title")} busy={reading}>
        <Table size="small" aria-label={t("participants.title")}>
          <TableHead>
            <TableRow>
              <TableCell padding="checkbox">
                <Checkbox checked={all} indeterminate={picked.length > 0 && !all} disabled={!shown.length} onChange={() => setChosen(new Set(all ? [] : shown.map((p) => p.id)))} slotProps={{ input: { "aria-label": t("participants.choose.all") } }} />
              </TableCell>
              <TableCell>{t("participants.person")}</TableCell>
              <TableCell sx={{ display: { xs: "none", sm: "table-cell" } }}>{t("participants.through")}</TableCell>
              <TableCell>{t("participants.status")}</TableCell>
              <TableCell sx={{ display: { xs: "none", md: "table-cell" } }}>{t("participants.period")}</TableCell>
              {visits ? <TableCell sx={{ display: { xs: "none", sm: "table-cell" } }}>{t("participants.last")}</TableCell> : null}
              <TableCell align="right">
                <Box component="span" sx={{ display: { xs: "none", md: "inline" } }}>
                  {t("participants.actions")}
                </Box>
                <Box component="span" sx={{ display: { md: "none" } }}>
                  <VisuallyHidden>{t("participants.actions")}</VisuallyHidden>
                </Box>
              </TableCell>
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
                  {/* A narrow screen has no room for these columns, so they are told under the name. */}
                  <Typography variant="caption" color="text.secondary" component="p" sx={{ display: { sm: "none" } }}>
                    {names.get(p.instance) ?? ""}
                  </Typography>
                  {visits && seen ? (
                    <Typography variant="caption" color="text.secondary" component="p" sx={{ display: { sm: "none" } }} suppressHydrationWarning>
                      {seen.at.has(p.account) ? t("participants.last.at", { when: lastOf(p.account) }) : lastOf(p.account)}
                    </Typography>
                  ) : null}
                </TableCell>
                <TableCell sx={{ display: { xs: "none", sm: "table-cell" } }}>{names.get(p.instance) ?? ""}</TableCell>
                <TableCell>
                  <StatusBadge label={t(`participants.status.${p.status}`)} tone={p.status === "active" ? "success" : "neutral"} />
                </TableCell>
                <TableCell sx={{ display: { xs: "none", md: "table-cell" } }}>
                  <Typography variant="body2" color="text.secondary">
                    {p.ends_at ? t("participants.period.until", { from: when(p.starts_at), to: when(p.ends_at) }) : t("participants.period.from", { from: when(p.starts_at) })}
                  </Typography>
                </TableCell>
                {visits ? (
                  <TableCell sx={{ display: { xs: "none", sm: "table-cell" } }}>
                    <Typography variant="body2" color="text.secondary" suppressHydrationWarning>
                      {unseen ? t("participants.last.unknown") : seen ? lastOf(p.account) : null}
                    </Typography>
                  </TableCell>
                ) : null}
                <TableCell align="right" sx={{ whiteSpace: "nowrap" }}>
                  <Box sx={{ display: { xs: "none", md: "block" } }}>
                    {given.has(p.instance) ? (
                      <Button variant="text" size="small" icon="visibility" aria-label={t("viewas.of", { name: p.name })} onClick={() => view(p)}>
                        {t("viewas.action")}
                      </Button>
                    ) : null}
                    <Button variant="text" size="small" icon="edit" aria-label={t("participants.edit.of", { name: p.name })} onClick={() => edit(p)}>
                      {t("participants.edit")}
                    </Button>
                  </Box>
                  {/* A narrow screen has no room for the buttons, so they are in a menu. */}
                  <Box sx={{ display: { md: "none" } }}>
                    <ItemMenu
                      label={t("participants.actions.of", { name: p.name })}
                      actions={[
                        given.has(p.instance) && { label: t("viewas.action"), icon: "visibility", onSelect: () => view(p) },
                        { label: t("participants.edit"), icon: "edit", onSelect: () => edit(p) },
                        { label: t("participants.remove"), icon: "person_remove", danger: true, onSelect: () => setRemoving([p]) },
                      ]}
                    />
                  </Box>
                </TableCell>
              </TableRow>
            ))}
            {shown.length === 0 ? (
              <TableRow>
                <TableCell colSpan={visits ? 7 : 6}>
                  <Typography color="text.secondary" sx={{ py: 3, textAlign: "center" }}>
                    {page.people ? t("participants.none.found") : t("participants.none")}
                  </Typography>
                </TableCell>
              </TableRow>
            ) : null}
          </TableBody>
        </Table>
      </ScrollRegion>
      {pager}
      <ViewAsDialog open={viewing !== null} place={{ scope: course.scope, name: course.full_name, home: courseHome(course.id) }} participant={viewing} onClose={() => setViewing(null)} />
      <EnrolDialog
        campus={campus}
        instances={instances.filter((i) => i.method === "manual")}
        open={enrolling}
        onClose={() => setEnrolling(false)}
        onDone={(all) => {
          if (all) setEnrolling(false);
          router.refresh();
        }}
      />
      <FormDialog
        open={editing !== null}
        title={editing ? t("participants.edit.title", { name: editing.name }) : ""}
        submit={t("participants.save")}
        busy={busy}
        maxWidth="xs"
        ready={Boolean(draft.starts) && (!draft.ends || draft.ends >= draft.starts)}
        onSubmit={() => {
          if (!editing) return;
          const body = { status: draft.active ? "active" : "suspended", starts_at: dayStart(draft.starts), ends_at: dayEnd(draft.ends), reason: null };
          void change([editing], (p) => browserApi(`/enrol/enrolments/${p.id}`, { method: "PUT", headers: versioned(p.version), body }), t("participants.saved")).then((done) => done && setEditing(null));
        }}
        onClose={() => setEditing(null)}
        actions={
          <Button variant="text" tone="danger" icon="person_remove" disabled={busy} onClick={() => editing && setRemoving([editing])}>
            {t("participants.remove")}
          </Button>
        }
      >
        <FormControlLabel control={<Switch checked={draft.active} onChange={(event) => setDraft({ ...draft, active: event.target.checked })} />} label={t("participants.edit.active")} />
        <TextField label={t("participants.edit.starts")} type="date" required width="short" value={draft.starts} onChange={(event) => setDraft({ ...draft, starts: event.target.value })} />
        <TextField label={t("participants.edit.ends")} hint={t("participants.enrol.until.hint")} type="date" width="short" value={draft.ends} error={draft.ends && draft.ends < draft.starts ? t("field.rule.after_starts_at") : undefined} onChange={(event) => setDraft({ ...draft, ends: event.target.value })} />
      </FormDialog>
      <ConfirmDialog
        open={removing !== null}
        title={t("participants.remove.title", { n: removing?.length ?? 0 })}
        confirmLabel={t("participants.remove")}
        cancelLabel={t("action.cancel")}
        tone="danger"
        busy={busy}
        onConfirm={() => {
          const list = removing ?? [];
          void change(list, remove, t("participants.removed", { n: list.length })).then(() => {
            setRemoving(null);
            setEditing(null);
          });
        }}
        onClose={() => setRemoving(null)}
      >
        {t("participants.remove.lead")}
      </ConfirmDialog>
    </Stack>
  );
}
