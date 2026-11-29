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
 * The feeds of a person: secret addresses a calendar application reads what they see from. An address is shown once,
 * when the feed is made; a feed is revoked when it is no longer wanted.
 */

import Dialog from "@mui/material/Dialog";
import DialogActions from "@mui/material/DialogActions";
import DialogContent from "@mui/material/DialogContent";
import DialogTitle from "@mui/material/DialogTitle";
import Stack from "@mui/material/Stack";
import Typography from "@mui/material/Typography";
import { useRouter } from "next/navigation";
import { useState } from "react";

import { Button, ConfirmDialog, Row, RowList, SectionCard, TextField, useToast } from "@kampus/ui";

import { browserApi } from "../../api/browser";
import { useI18n } from "../../i18n/I18nProvider";
import type { Feed } from "./types";

/** The props of `Feeds`. */
export interface FeedsProps {
  /** The feeds in use: a revoked one is of no use to anyone and is not listed. */
  readonly feeds: readonly Feed[];
}

/** `<Feeds feeds={feeds} />` */
export function Feeds({ feeds }: FeedsProps) {
  const { t, day, relative } = useI18n();
  const router = useRouter();
  const toast = useToast();
  const [naming, setNaming] = useState<string | null>(null);
  const [address, setAddress] = useState<string | null>(null);
  const [revoking, setRevoking] = useState<Feed | null>(null);
  const [busy, setBusy] = useState(false);

  async function make() {
    if (!naming?.trim()) return;
    setBusy(true);
    try {
      const made = await browserApi<{ readonly url: string }>("/calendar/feeds", { method: "POST", body: { name: naming.trim() } });
      setNaming(null);
      setAddress(`${window.location.origin}${made.url}.ics`);
      router.refresh();
    } catch {
      toast(t("error.generic"), "danger");
    } finally {
      setBusy(false);
    }
  }

  async function revoke(feed: Feed) {
    setBusy(true);
    try {
      await browserApi(`/calendar/feeds/${feed.id}`, { method: "DELETE" });
      toast(t("calendar.feeds.revoked"), "success");
      router.refresh();
    } catch {
      toast(t("error.generic"), "danger");
    } finally {
      setBusy(false);
      setRevoking(null);
    }
  }

  async function copy() {
    if (!address) return;
    try {
      await navigator.clipboard.writeText(address);
      toast(t("calendar.feeds.copied"), "success");
    } catch {
      toast(t("error.generic"), "danger");
    }
  }

  return (
    <SectionCard
      icon="rss_feed"
      title={t("calendar.feeds")}
      lead={t("calendar.feeds.lead")}
      actions={
        <Button variant="outlined" icon="add" onClick={() => setNaming("")}>
          {t("calendar.feeds.add")}
        </Button>
      }
    >
      {feeds.length ? (
        <RowList label={t("calendar.feeds")}>
          {feeds.map((feed) => (
            <Row
              key={feed.id}
              icon="rss_feed"
              title={feed.name}
              meta={
                <Stack direction="row" spacing={1} sx={{ alignItems: "center", flexWrap: "wrap", rowGap: 0.5 }}>
                  <span suppressHydrationWarning>{t("calendar.feeds.made", { day: day(feed.created_at) })}</span>
                  <span suppressHydrationWarning>{feed.last_used_at ? t("calendar.feeds.used", { when: relative(feed.last_used_at) }) : t("calendar.feeds.unused")}</span>
                </Stack>
              }
              actions={
                <Button variant="text" tone="danger" size="small" icon="block" aria-label={t("calendar.feeds.revoke.of", { name: feed.name })} onClick={() => setRevoking(feed)}>
                  {t("calendar.feeds.revoke")}
                </Button>
              }
            />
          ))}
        </RowList>
      ) : (
        <Typography color="text.secondary">{t("calendar.feeds.none")}</Typography>
      )}
      <Dialog open={naming !== null} onClose={() => !busy && setNaming(null)} fullWidth maxWidth="xs">
        <DialogTitle>{t("calendar.feeds.add")}</DialogTitle>
        <DialogContent>
          <Stack
            component="form"
            id="calendar-feed"
            sx={{ pt: 1 }}
            onSubmit={(event) => {
              event.preventDefault();
              void make();
            }}
          >
            <TextField label={t("calendar.feeds.name")} hint={t("calendar.feeds.name.hint")} required autoFocus value={naming ?? ""} inputProps={{ maxLength: 100 }} onChange={(event) => setNaming(event.target.value)} />
          </Stack>
        </DialogContent>
        <DialogActions>
          <Button variant="text" disabled={busy} onClick={() => setNaming(null)}>
            {t("changes.discard")}
          </Button>
          <Button variant="filled" type="submit" form="calendar-feed" icon="add" busy={busy} disabled={!naming?.trim()}>
            {t("calendar.feeds.add")}
          </Button>
        </DialogActions>
      </Dialog>
      <Dialog open={address !== null} onClose={() => setAddress(null)} fullWidth maxWidth="sm">
        <DialogTitle>{t("calendar.feeds.address")}</DialogTitle>
        <DialogContent>
          <Stack spacing={2} sx={{ pt: 1 }}>
            <Typography color="text.secondary">{t("calendar.feeds.address.lead")}</Typography>
            <TextField label={t("calendar.feeds.address")} value={address ?? ""} inputProps={{ readOnly: true }} onFocus={(event) => event.target.select()} />
          </Stack>
        </DialogContent>
        <DialogActions>
          <Button variant="text" icon="content_copy" onClick={() => void copy()}>
            {t("calendar.feeds.copy")}
          </Button>
          <Button variant="filled" onClick={() => setAddress(null)}>
            {t("calendar.feeds.done")}
          </Button>
        </DialogActions>
      </Dialog>
      <ConfirmDialog open={revoking !== null} title={t("calendar.feeds.revoke")} confirmLabel={t("calendar.feeds.revoke")} cancelLabel={t("changes.discard")} tone="danger" busy={busy} onClose={() => setRevoking(null)} onConfirm={() => revoking && void revoke(revoking)}>
        {revoking ? t("calendar.feeds.revoke.lead", { name: revoking.name }) : null}
      </ConfirmDialog>
    </SectionCard>
  );
}
