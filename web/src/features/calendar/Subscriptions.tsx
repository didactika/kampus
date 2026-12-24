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

import Stack from "@mui/material/Stack";
import Typography from "@mui/material/Typography";
import { useState } from "react";

import { Button, ConfirmDialog, Row, RowList, SectionCard, SelectField, StatusBadge, TextField, useToast } from "@kampus/ui";

import { browserApi } from "../../api/browser";
import { useI18n } from "../../i18n/I18nProvider";
import { Failure } from "../shell/Failure";
import { FormDialog } from "../shell/FormDialog";
import { useAction } from "../shell/useAction";
import { useRead } from "../shell/useRead";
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
  const { busy, run, problems, forget } = useAction({ words: { "calendar.subscription_address_refused": t("calendar.subscriptions.refused"), "calendar.subscription_invalid": t("calendar.subscriptions.invalid"), "calendar.subscription_exists": t("calendar.subscriptions.exists") } });
  const [chosen, setChosen] = useState<string | null>(null);
  const [adding, setAdding] = useState<Draft | null>(null);
  const [removing, setRemoving] = useState<Subscription | null>(null);
  const scope = calendars.some((c) => c.scope === chosen) ? chosen : (calendars[0]?.scope ?? null);

  const { data: list = [], failure, again } = useRead<readonly Subscription[]>(scope ? `/calendar/scopes/${scope}/subscriptions` : null);

  if (!scope) return null;

  /** Runs a change of what the calendar shows of others, which is then read again; what it says is told. */
  const act = (change: () => Promise<string>) =>
    run(async () => {
      toast(await change(), "success");
      again();
      onRead();
    });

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
        {failure ? (
          <Failure error={failure as Error} onRetry={again} />
        ) : list.length ? (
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
      <FormDialog
        open={adding !== null}
        title={t("calendar.subscriptions.add")}
        lead={t("calendar.subscriptions.add.lead", { name: nameOf(scope) })}
        submit={t("calendar.subscriptions.add")}
        icon="add"
        busy={busy}
        ready={Boolean(adding?.title.trim() && adding.url.trim())}
        onSubmit={() =>
          adding &&
          void act(async () => {
            await browserApi(`/calendar/scopes/${scope}/subscriptions`, { method: "POST", body: { title: adding.title.trim(), url: adding.url.trim(), refresh_minutes: Number(adding.every) } });
            setAdding(null);
            return t("calendar.subscriptions.added");
          })
        }
        onClose={() => setAdding(null)}
      >
        {adding ? (
          <>
            <TextField label={t("calendar.subscriptions.title")} required autoFocus value={adding.title} inputProps={{ maxLength: 255 }} error={problems["title"]} onChange={(event) => (forget("title"), setAdding({ ...adding, title: event.target.value }))} />
            <TextField label={t("calendar.subscriptions.url")} hint={t("calendar.subscriptions.url.hint")} required type="url" value={adding.url} error={problems["url"]} onChange={(event) => (forget("url"), setAdding({ ...adding, url: event.target.value }))} />
            <SelectField label={t("calendar.subscriptions.every")} width="medium" value={adding.every} onChange={(value) => setAdding({ ...adding, every: value })} options={EVERY.map((minutes) => ({ value: String(minutes), label: every(minutes) }))} />
          </>
        ) : null}
      </FormDialog>
      <ConfirmDialog
        open={removing !== null}
        title={t("calendar.subscriptions.remove")}
        confirmLabel={t("calendar.subscriptions.remove")}
        cancelLabel={t("action.cancel")}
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
