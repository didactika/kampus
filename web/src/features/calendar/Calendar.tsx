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
 * The calendar of a person, or of one course: a month, a week or an agenda of what they see, in their own time, with
 * the calendars it comes from told by colour and shown or hidden; entries are added, changed and deleted here, and one
 * occurrence of an entry that repeats is moved, left out or put back.
 */

import Alert from "@mui/material/Alert";
import Box from "@mui/material/Box";
import IconButton from "@mui/material/IconButton";
import Paper from "@mui/material/Paper";
import Stack from "@mui/material/Stack";
import Tooltip from "@mui/material/Tooltip";
import Typography from "@mui/material/Typography";
import { useCallback, useEffect, useMemo, useState, useSyncExternalStore } from "react";

import { Button, ConfirmDialog, Icon, Loading, ViewToggle, useToast } from "@kampus/ui";

import { browserApi } from "../../api/browser";
import { ApiError } from "../../api/problem";
import { useI18n } from "../../i18n/I18nProvider";
import { EmptyState } from "../shell/EmptyState";
import { addDays, dayKey, dayOf, daysOf, daysWith, firstDayOf, LAYOUTS, step, type CalendarLayout } from "./dates";
import { CalendarFilter } from "./CalendarFilter";
import { DayList } from "./DayList";
import { draftOfEntry, draftOfNew, draftOfOccurrence, fieldsOf, momentsOf, type Draft } from "./draft";
import { EntryDialog } from "./EntryDialog";
import { ItemButton } from "./ItemButton";
import { ItemDialog } from "./ItemDialog";
import { MonthGrid } from "./MonthGrid";
import { Subscriptions } from "./Subscriptions";
import { calendarOf, colourOf, keyOf, OWN, type Agenda, type CalendarEntry, type CalendarItem, type CourseCalendar, type Followed } from "./types";

/** The props of `Calendar`. */
export interface CalendarProps {
  /** The layout and the day the address asks for. */
  readonly initial: { readonly view?: string; readonly day?: string };
  /** One course whose calendar is shown alone, instead of everything the person follows. */
  readonly course?: CourseCalendar;
}

/** Nothing to listen to: only whether the page runs in the browser, where the reader's time is known. */
const never = () => () => undefined;

/** `<Calendar initial={{ view: "month" }} />` */
export function Calendar({ initial, course }: CalendarProps) {
  const { t, language } = useI18n();
  const toast = useToast();
  const inBrowser = useSyncExternalStore(never, () => true, () => false);
  const first = useMemo(() => firstDayOf(language), [language]);
  const [layout, setLayout] = useState<CalendarLayout>(LAYOUTS.includes(initial.view as CalendarLayout) ? (initial.view as CalendarLayout) : "month");
  const [anchorKey, setAnchorKey] = useState<string | null>(initial.day ?? null);
  const [agenda, setAgenda] = useState<Agenda | null>(null);
  const [failed, setFailed] = useState(false);
  const [version, setVersion] = useState(0);
  const [hidden, setHidden] = useState<readonly string[]>([]);
  const [selected, setSelected] = useState<CalendarItem | null>(null);
  const [draft, setDraft] = useState<Draft | null>(null);
  const [removing, setRemoving] = useState<CalendarItem | null>(null);
  const [left, setLeft] = useState<CalendarItem | null>(null);
  const [busy, setBusy] = useState(false);

  const anchor = useMemo(() => dayOf(anchorKey), [anchorKey]);
  const days = useMemo(() => daysOf(layout, anchor, first), [layout, anchor, first]);
  const today = inBrowser ? dayKey(new Date()) : "";

  useEffect(() => {
    if (!inBrowser) return undefined;
    let stale = false;
    const from = days[0] ?? anchor;
    const to = addDays(days.at(-1) ?? anchor, 1);
    const window = `from=${encodeURIComponent(from.toISOString())}&to=${encodeURIComponent(to.toISOString())}`;
    const reading: Promise<Agenda> = course
      ? browserApi<CalendarItem[]>(`/calendar/courses/${course.id}/calendar?${window}`).then((items) => ({ items, calendars: [{ scope: course.scope, kind: "course", course: course.id, name: course.name, manages: course.manages }] }))
      : browserApi<Agenda>(`/calendar/agenda?${window}`);
    reading
      .then((read) => {
        if (stale) return;
        setAgenda(read);
        setFailed(false);
      })
      .catch(() => {
        if (!stale) setFailed(true);
      });
    return () => {
      stale = true;
    };
  }, [inBrowser, days, anchor, course, version]);

  const calendars: readonly Followed[] = useMemo(() => agenda?.calendars ?? [], [agenda]);
  const nameOf = useCallback(
    (key: string) => {
      if (key === OWN) return t("calendar.own");
      const found = calendars.find((c) => c.scope === key);
      return found?.name ?? t("calendar.campus");
    },
    [calendars, t],
  );
  const keys = useMemo(() => [...(course ? [] : [OWN]), ...calendars.map((c) => c.scope)], [calendars, course]);
  const adds = useMemo(() => [...(course ? [] : [{ value: OWN, label: t("calendar.own") }]), ...calendars.filter((c) => c.manages).map((c) => ({ value: c.scope, label: c.name ?? t("calendar.campus") }))], [calendars, course, t]);

  const byDay = useMemo(() => {
    const map = new Map<string, CalendarItem[]>();
    for (const item of agenda?.items ?? []) {
      if (hidden.includes(calendarOf(item))) continue;
      for (const key of daysWith(new Date(item.starts_at), item.ends_at ? new Date(item.ends_at) : null, days)) {
        const list = map.get(key);
        if (list) list.push(item);
        else map.set(key, [item]);
      }
    }
    return map;
  }, [agenda, hidden, days]);

  const time = useMemo(() => new Intl.DateTimeFormat(language, { timeStyle: "short" }), [language]);
  const whole = useMemo(() => new Intl.DateTimeFormat(language, { weekday: "long", day: "numeric", month: "long", year: "numeric" }), [language]);
  const brief = useMemo(() => new Intl.DateTimeFormat(language, { weekday: "short", day: "numeric", month: "short" }), [language]);
  const moment = useMemo(() => new Intl.DateTimeFormat(language, { dateStyle: "full", timeStyle: "short" }), [language]);
  const title = useMemo(() => {
    if (!inBrowser) return "";
    if (layout === "month") return new Intl.DateTimeFormat(language, { month: "long", year: "numeric" }).format(anchor);
    const range = new Intl.DateTimeFormat(language, { day: "numeric", month: "short", year: "numeric" });
    return range.formatRange(days[0] ?? anchor, days.at(-1) ?? anchor);
  }, [inBrowser, layout, language, anchor, days]);

  /** When an item happens, told whole. */
  function when(item: CalendarItem): string {
    const starts = new Date(item.starts_at);
    const ends = item.ends_at ? new Date(item.ends_at) : null;
    if (item.all_day) {
      const last = ends ? new Date(Math.max(starts.getTime(), ends.getTime() - 1)) : starts;
      return dayKey(last) === dayKey(starts) ? whole.format(starts) : whole.formatRange(starts, last);
    }
    return ends && ends.getTime() > starts.getTime() ? moment.formatRange(starts, ends) : moment.format(starts);
  }

  function show(next: CalendarLayout, key: string | null) {
    setLayout(next);
    setAnchorKey(key);
    const query = new URLSearchParams();
    if (next !== "month") query.set("view", next);
    if (key) query.set("day", key);
    const text = query.toString();
    window.history.replaceState(null, "", text ? `?${text}` : window.location.pathname);
  }

  async function act(run: () => Promise<unknown>, done: string): Promise<boolean> {
    setBusy(true);
    try {
      await run();
      toast(done, "success");
      setVersion((v) => v + 1);
      return true;
    } catch (error) {
      const code = error instanceof ApiError ? error.code : "";
      toast(error instanceof ApiError && error.status === 412 ? t("calendar.changed") : code === "calendar.entry_invalid" || code === "calendar.occurrence_invalid" ? t("calendar.invalid") : t("error.generic"), "danger");
      return false;
    } finally {
      setBusy(false);
    }
  }

  async function change(item: CalendarItem) {
    if (!item.entry) return;
    setBusy(true);
    try {
      setDraft(draftOfEntry(await browserApi<CalendarEntry>(`/calendar/entries/${item.entry}`)));
      setSelected(null);
    } catch {
      toast(t("error.generic"), "danger");
    } finally {
      setBusy(false);
    }
  }

  async function save(written: Draft) {
    const zone = Intl.DateTimeFormat().resolvedOptions().timeZone;
    const fields = fieldsOf(written, zone);
    const moments = momentsOf(written);
    if (!fields || !moments) return;
    let saved = false;
    if (written.kind === "new") {
      saved = await act(() => browserApi("/calendar/entries", { method: "POST", body: { ...fields, ...(written.calendar === OWN ? {} : { scope: written.calendar }) } }), t("calendar.entry.added"));
    } else if (written.kind === "entry" && written.entry) {
      saved = await act(() => browserApi(`/calendar/entries/${written.entry}`, { method: "PUT", body: fields, headers: { "If-Match": `"${written.version}"` } }), t("calendar.entry.saved"));
    } else if (written.entry && written.occurrence) {
      const body = { title: written.title.trim(), starts_at: moments.starts.toISOString(), ends_at: moments.ends.toISOString() };
      saved = await act(() => browserApi(`/calendar/entries/${written.entry}/occurrences/${encodeURIComponent(written.occurrence ?? "")}`, { method: "PUT", body }), t("calendar.occurrence.saved"));
    }
    if (saved) setDraft(null);
  }

  async function leaveOut(item: CalendarItem) {
    if (!item.entry || !item.occurrence) return;
    const done = await act(() => browserApi(`/calendar/entries/${item.entry}/occurrences/${encodeURIComponent(item.occurrence ?? "")}`, { method: "PUT", body: { cancelled: true } }), t("calendar.occurrence.cancelled"));
    if (done) {
      setLeft(item);
      setSelected(null);
    }
  }

  async function putBack(item: CalendarItem) {
    if (!item.entry || !item.occurrence) return;
    const done = await act(() => browserApi(`/calendar/entries/${item.entry}/occurrences/${encodeURIComponent(item.occurrence ?? "")}`, { method: "DELETE" }), t("calendar.occurrence.restored"));
    if (done) {
      setLeft(null);
      setSelected(null);
    }
  }

  const changes = (item: CalendarItem) => item.kind === "entry" && (item.scope ? calendars.some((c) => c.scope === item.scope && c.manages) : !course);
  const hrefOf = (item: CalendarItem) => {
    const followed = item.course_module && !course ? calendars.find((c) => c.scope === item.scope) : undefined;
    return followed?.course ? `/courses/${followed.course}` : null;
  };
  const render = (shape: "line" | "stacked" | "row") =>
    function Item(item: CalendarItem) {
      const starts = new Date(item.starts_at);
      const clock = item.all_day ? null : time.format(starts);
      return <ItemButton key={keyOf(item)} item={item} shape={shape} colour={colourOf(calendarOf(item), calendars)} time={clock} label={`${clock ?? t("calendar.entry.allday")}, ${item.title}, ${item.kind === "entry" || item.kind === "imported" ? "" : `${t(`calendar.${item.kind}`)}, `}${nameOf(calendarOf(item))}`} onOpen={setSelected} />;
    };
  const add = adds.length
    ? (day: Date) => (
        <Tooltip title={t("calendar.entry.add")}>
          <IconButton size="small" aria-label={t("calendar.entry.add.on", { day: brief.format(day) })} onClick={() => setDraft(draftOfNew(day, adds[0]?.value ?? OWN))}>
            <Icon name="add" size="small" />
          </IconButton>
        </Tooltip>
      )
    : undefined;
  const nothing = agenda !== null && byDay.size === 0;

  return (
    <Stack spacing={2.5}>
      <Paper variant="outlined" sx={{ p: { xs: 1.5, md: 2 }, borderRadius: 3 }}>
        <Stack direction={{ xs: "column", md: "row" }} spacing={1.5} sx={{ alignItems: { md: "center" }, justifyContent: "space-between", mb: 2 }}>
          <Stack direction="row" spacing={0.5} sx={{ alignItems: "center", flexWrap: "wrap", rowGap: 1 }}>
            <Button variant="outlined" icon="today" onClick={() => show(layout, null)}>
              {t("calendar.today")}
            </Button>
            <Tooltip title={t(`calendar.previous.${layout}`)}>
              <IconButton aria-label={t(`calendar.previous.${layout}`)} onClick={() => show(layout, dayKey(step(layout, anchor, -1)))}>
                <Icon name="chevron_left" />
              </IconButton>
            </Tooltip>
            <Tooltip title={t(`calendar.next.${layout}`)}>
              <IconButton aria-label={t(`calendar.next.${layout}`)} onClick={() => show(layout, dayKey(step(layout, anchor, 1)))}>
                <Icon name="chevron_right" />
              </IconButton>
            </Tooltip>
            <Typography component="h2" variant="h6" aria-live="polite" sx={{ ml: 1, textTransform: "capitalize" }} suppressHydrationWarning>
              {title}
            </Typography>
          </Stack>
          <Stack direction="row" spacing={1.5} sx={{ alignItems: "center", flexWrap: "wrap", rowGap: 1 }}>
            <ViewToggle
              label={t("calendar.layout")}
              value={layout}
              onChange={(value) => show(value as CalendarLayout, anchorKey)}
              options={[
                { value: "month", label: t("calendar.layout.month"), icon: "calendar_view_month" },
                { value: "week", label: t("calendar.layout.week"), icon: "calendar_view_week" },
                { value: "agenda", label: t("calendar.layout.agenda"), icon: "view_agenda" },
              ]}
            />
            {adds.length ? (
              <Button variant="filled" icon="add" onClick={() => setDraft(draftOfNew(inBrowser && days.some((d) => dayKey(d) === today) ? new Date() : anchor, adds[0]?.value ?? OWN))}>
                {t("calendar.entry.add")}
              </Button>
            ) : null}
          </Stack>
        </Stack>
        {keys.length > 1 ? (
          <Box sx={{ mb: 2 }}>
            <CalendarFilter keys={keys} hidden={hidden} nameOf={nameOf} colourOf={(key) => colourOf(key, calendars)} onChange={setHidden} />
          </Box>
        ) : null}
        {left ? (
          <Alert
            severity="info"
            sx={{ mb: 2 }}
            onClose={() => setLeft(null)}
            action={
              <Button variant="text" icon="undo" disabled={busy} onClick={() => void putBack(left)}>
                {t("calendar.occurrence.restore")}
              </Button>
            }
          >
            {t("calendar.occurrence.left", { title: left.title, day: brief.format(new Date(left.starts_at)) })}
          </Alert>
        ) : null}
        {failed ? <Alert severity="error">{t("calendar.failed")}</Alert> : null}
        {!inBrowser || (agenda === null && !failed) ? (
          <Box sx={{ display: "grid", placeItems: "center", minBlockSize: 320 }}>
            <Loading label={t("calendar.loading")} />
          </Box>
        ) : layout === "month" ? (
          <Box sx={{ overflowX: "auto" }}>
            <Box sx={{ minInlineSize: { md: 560 } }}>
              <MonthGrid
                days={days}
                month={anchor.getMonth()}
                today={today}
                items={byDay}
                weekday={(day) => ({ short: new Intl.DateTimeFormat(language, { weekday: "short" }).format(day), long: new Intl.DateTimeFormat(language, { weekday: "long" }).format(day) })}
                dayLabel={(day) => whole.format(day)}
                count={(count) => t("calendar.items", { n: count })}
                more={(count) => t("calendar.more", { n: count })}
                render={render("line")}
                onDay={(day) => show("week", dayKey(day))}
              />
            </Box>
          </Box>
        ) : nothing && layout === "agenda" ? (
          <EmptyState icon="calendar_month" message={t("calendar.empty")} />
        ) : (
          <DayList days={days} columns={layout === "week"} today={today} items={byDay} dayLabel={(day) => (layout === "week" ? brief.format(day) : whole.format(day))} nothing={t("calendar.nothing")} render={render(layout === "week" ? "stacked" : "row")} add={add} />
        )}
      </Paper>
      <Subscriptions calendars={calendars.filter((c) => c.manages)} nameOf={nameOf} onRead={() => setVersion((v) => v + 1)} />
      <ItemDialog
        item={selected}
        when={selected ? when(selected) : ""}
        calendar={selected ? nameOf(calendarOf(selected)) : ""}
        href={selected ? hrefOf(selected) : null}
        changes={selected ? changes(selected) : false}
        busy={busy}
        onChange={(item) => void change(item)}
        onChangeOccurrence={(item) => {
          setDraft(draftOfOccurrence(item));
          setSelected(null);
        }}
        onCancelOccurrence={(item) => void leaveOut(item)}
        onRestoreOccurrence={(item) => void putBack(item)}
        onDelete={(item) => {
          setRemoving(item);
          setSelected(null);
        }}
        onClose={() => setSelected(null)}
      />
      <EntryDialog draft={draft} calendars={adds} busy={busy} onChange={setDraft} onSave={(written) => void save(written)} onClose={() => setDraft(null)} />
      <ConfirmDialog
        open={removing !== null}
        title={t("calendar.entry.delete")}
        confirmLabel={t("calendar.entry.delete")}
        cancelLabel={t("changes.discard")}
        tone="danger"
        busy={busy}
        onClose={() => setRemoving(null)}
        onConfirm={() => removing?.entry && void act(() => browserApi(`/calendar/entries/${removing.entry}`, { method: "DELETE" }), t("calendar.entry.deleted")).then((ok) => ok && setRemoving(null))}
      >
        {removing ? t(removing.occurrence ? "calendar.entry.delete.lead.all" : "calendar.entry.delete.lead", { title: removing.title }) : null}
      </ConfirmDialog>
    </Stack>
  );
}
