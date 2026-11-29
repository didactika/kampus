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
 * The calendars of other systems shown in a calendar the person manages: each read from an address every so often,
 * added, read again now and removed with its events.
 */

import Dialog from "@mui/material/Dialog";
import DialogActions from "@mui/material/DialogActions";
import DialogContent from "@mui/material/DialogContent";
import DialogTitle from "@mui/material/DialogTitle";
import Stack from "@mui/material/Stack";
import Typography from "@mui/material/Typography";
import { useEffect, useState } from "react";

import { Button, ConfirmDialog, Row, RowList, SectionCard, SelectField, StatusBadge, TextField, useToast } from "@kampus/ui";

import { browserApi } from "../../api/browser";
import { ApiError } from "../../api/problem";
import { useI18n } from "../../i18n/I18nProvider";
import type { Followed, Subscription } from "./types";

/** Every how many minutes a calendar may be read. */
const EVERY = [15, 60, 360, 1440, 10080] as const;

/** The props of `Subscriptions`. */
export interface SubscriptionsProps {
  /** The calendars the person manages. */
  readonly calendars: readonly Followed[];
  /** The name of a calendar, by its scope. */
  readonly nameOf: (scope: string) => string;
  /** Tells the calendar that events were read, so it reads its window again. */
  readonly onRead: () => void;
}

/** What the form of a new subscription holds. */
interface Draft {
  readonly title: string;
  readonly url: string;
  readonly every: string;
}

/** An empty form. */
const EMPTY: Draft = { title: "", url: "", every: "360" };

/** `<Subscriptions calendars={managed} nameOf={nameOf} onRead={reload} />` */
export function Subscriptions({ calendars, nameOf, onRead }: SubscriptionsProps) {
  const { t, relative } = useI18n();
  const toast = useToast();
  const [chosen, setChosen] = useState<string | null>(null);
  const [read, setRead] = useState<{ readonly scope: string; readonly list: readonly Subscription[] } | null>(null);
  const [version, setVersion] = useState(0);
  const [adding, setAdding] = useState<Draft | null>(null);
  const [removing, setRemoving] = useState<Subscription | null>(null);
  const [busy, setBusy] = useState(false);
  const scope = calendars.some((c) => c.scope === chosen) ? chosen : (calendars[0]?.scope ?? null);

  useEffect(() => {
    if (!scope) return undefined;
    let stale = false;
    browserApi<Subscription[]>(`/calendar/scopes/${scope}/subscriptions`)
      .then((list) => {
        if (!stale) setRead({ scope, list });
      })
      .catch(() => {
        if (!stale) setRead({ scope, list: [] });
      });
    return () => {
      stale = true;
    };
  }, [scope, version]);

  if (!scope) return null;
  const list = read?.scope === scope ? read.list : [];

  async function act(run: () => Promise<string>): Promise<boolean> {
    setBusy(true);
    try {
      toast(await run(), "success");
      setVersion((v) => v + 1);
      onRead();
      return true;
    } catch (error) {
      const code = error instanceof ApiError ? error.code : "";
      toast(code === "calendar.subscription_address_refused" ? t("calendar.subscriptions.refused") : code === "calendar.subscription_invalid" ? t("calendar.subscriptions.invalid") : t("error.generic"), "danger");
      return false;
    } finally {
      setBusy(false);
    }
  }

  const every = (minutes: number) => (minutes % 1440 === 0 ? t("calendar.subscriptions.every.days", { n: minutes / 1440 }) : minutes % 60 === 0 ? t("calendar.subscriptions.every.hours", { n: minutes / 60 }) : t("calendar.subscriptions.every.minutes", { n: minutes }));

  return (
    <SectionCard
      icon="sync"
      title={t("calendar.subscriptions")}
      lead={t("calendar.subscriptions.lead")}
      actions={
        <Button variant="outlined" icon="add" onClick={() => setAdding(EMPTY)}>
          {t("calendar.subscriptions.add")}
        </Button>
      }
    >
      <Stack spacing={2}>
        {calendars.length > 1 ? <SelectField label={t("calendar.subscriptions.of")} width="long" value={scope} onChange={setChosen} options={calendars.map((c) => ({ value: c.scope, label: nameOf(c.scope) }))} /> : null}
        {list.length ? (
          <RowList label={t("calendar.subscriptions")}>
            {list.map((subscription) => (
              <Row
                key={subscription.id}
                icon="sync"
                title={subscription.title}
                meta={
                  <Stack direction="row" spacing={1} sx={{ alignItems: "center", flexWrap: "wrap", rowGap: 0.5 }}>
                    <span>{every(subscription.refresh_minutes)}</span>
                    <span suppressHydrationWarning>{subscription.last_refreshed_at ? t("calendar.subscriptions.read", { when: relative(subscription.last_refreshed_at) }) : t("calendar.subscriptions.unread")}</span>
                    {subscription.last_error ? <StatusBadge label={t("calendar.subscriptions.failing")} tone="warning" /> : null}
                  </Stack>
                }
                actions={
                  <Stack direction="row" spacing={0.5}>
                    <Button
                      variant="text"
                      size="small"
                      icon="sync"
                      disabled={busy}
                      aria-label={t("calendar.subscriptions.refresh.of", { name: subscription.title })}
                      onClick={() =>
                        void act(async () => {
                          const done = await browserApi<{ readonly added: number; readonly changed: number; readonly removed: number }>(`/calendar/subscriptions/${subscription.id}/refresh`, { method: "POST" });
                          return t("calendar.subscriptions.refreshed", { added: done.added, changed: done.changed, removed: done.removed });
                        })
                      }
                    >
                      {t("calendar.subscriptions.refresh")}
                    </Button>
                    <Button variant="text" tone="danger" size="small" icon="delete" disabled={busy} aria-label={t("calendar.subscriptions.remove.of", { name: subscription.title })} onClick={() => setRemoving(subscription)}>
                      {t("calendar.subscriptions.remove")}
                    </Button>
                  </Stack>
                }
              />
            ))}
          </RowList>
        ) : (
          <Typography color="text.secondary">{t("calendar.subscriptions.none")}</Typography>
        )}
      </Stack>
      <Dialog open={adding !== null} onClose={() => !busy && setAdding(null)} fullWidth maxWidth="sm">
        <DialogTitle>{t("calendar.subscriptions.add")}</DialogTitle>
        <DialogContent>
          {adding ? (
            <Stack spacing={2} sx={{ pt: 1 }}>
              <Typography color="text.secondary">{t("calendar.subscriptions.add.lead", { name: nameOf(scope) })}</Typography>
              <TextField label={t("calendar.subscriptions.title")} required value={adding.title} inputProps={{ maxLength: 255 }} onChange={(event) => setAdding({ ...adding, title: event.target.value })} />
              <TextField label={t("calendar.subscriptions.url")} hint={t("calendar.subscriptions.url.hint")} required type="url" value={adding.url} onChange={(event) => setAdding({ ...adding, url: event.target.value })} />
              <SelectField label={t("calendar.subscriptions.every")} width="medium" value={adding.every} onChange={(value) => setAdding({ ...adding, every: value })} options={EVERY.map((minutes) => ({ value: String(minutes), label: every(minutes) }))} />
            </Stack>
          ) : null}
        </DialogContent>
        <DialogActions>
          <Button variant="text" disabled={busy} onClick={() => setAdding(null)}>
            {t("changes.discard")}
          </Button>
          <Button
            variant="filled"
            icon="add"
            busy={busy}
            disabled={!adding?.title.trim() || !adding.url.trim()}
            onClick={() =>
              adding &&
              void act(async () => {
                await browserApi(`/calendar/scopes/${scope}/subscriptions`, { method: "POST", body: { title: adding.title.trim(), url: adding.url.trim(), refresh_minutes: Number(adding.every) } });
                return t("calendar.subscriptions.added");
              }).then((ok) => ok && setAdding(null))
            }
          >
            {t("calendar.subscriptions.add")}
          </Button>
        </DialogActions>
      </Dialog>
      <ConfirmDialog
        open={removing !== null}
        title={t("calendar.subscriptions.remove")}
        confirmLabel={t("calendar.subscriptions.remove")}
        cancelLabel={t("changes.discard")}
        tone="danger"
        busy={busy}
        onClose={() => setRemoving(null)}
        onConfirm={() =>
          removing &&
          void act(async () => {
            await browserApi(`/calendar/subscriptions/${removing.id}`, { method: "DELETE" });
            return t("calendar.subscriptions.removed");
          }).then((ok) => ok && setRemoving(null))
        }
      >
        {removing ? t("calendar.subscriptions.remove.lead", { name: removing.title }) : null}
      </ConfirmDialog>
    </SectionCard>
  );
}
