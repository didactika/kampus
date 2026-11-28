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
 * Open sessions, each with its device, when it started and was last used, and a way to end it; the person's own in
 * the security of their account, or someone's in the administration, which may also sign them out everywhere.
 */

import Box from "@mui/material/Box";
import Stack from "@mui/material/Stack";
import { useState } from "react";

import { Button, ConfirmDialog, RowList, Row, SectionCard, useToast } from "@kampus/ui";

import { browserApi } from "../../api/browser";
import type { SessionSummary } from "../../api/types";
import { useI18n } from "../../i18n/I18nProvider";
import { EmptyState } from "../shell/EmptyState";
import { deviceOf } from "./device";

/** How many sessions show before the rest are asked for. */
const SHOWN = 6;

/** The props of `SessionList`. */
export interface SessionListProps {
  readonly sessions: readonly SessionSummary[];
  /** Where the sessions are read and ended, such as `/identity/me/sessions`. */
  readonly path: string;
  /** What the card says under its title. */
  readonly lead: string;
  /** Whether it offers to end every session at once, asking first. */
  readonly everywhere?: boolean;
}

/** `<SessionList sessions={…} path="/identity/me/sessions" lead={…} />` */
export function SessionList({ sessions, path, lead, everywhere = false }: SessionListProps) {
  const { t, date, relative } = useI18n();
  const toast = useToast();
  const [items, setItems] = useState(sessions);
  const [all, setAll] = useState(false);
  const [asking, setAsking] = useState(false);
  const [busy, setBusy] = useState(false);
  const name = (client: string | null | undefined) => {
    const device = deviceOf(client);
    if (!device) return t("sessions.unknown");
    return device.system ? t("sessions.device", { browser: device.browser, system: device.system }) : device.browser;
  };

  async function close(id: string) {
    try {
      await browserApi(`${path}/${id}`, { method: "DELETE" });
      setItems((list) => list.filter((s) => s.id !== id));
      toast(t("sessions.closed"), "success");
    } catch {
      toast(t("error.generic"), "danger");
    }
  }

  async function closeAll() {
    setBusy(true);
    try {
      await browserApi(path, { method: "DELETE" });
      setItems([]);
      toast(t("sessions.everywhere.done"), "success");
    } catch {
      toast(t("error.generic"), "danger");
    } finally {
      setBusy(false);
      setAsking(false);
    }
  }

  return (
    <SectionCard
      icon="devices"
      title={t("sessions.title")}
      lead={lead}
      actions={
        everywhere && items.length ? (
          <Button variant="outlined" tone="danger" icon="logout" onClick={() => setAsking(true)}>
            {t("sessions.everywhere")}
          </Button>
        ) : undefined
      }
    >
      {items.length === 0 ? (
        <EmptyState compact icon="devices" message={t("sessions.empty")} />
      ) : (
        <Stack spacing={1}>
          <RowList label={t("sessions.title")}>
            {(all ? items : items.slice(0, SHOWN)).map((session) => (
              <Row
                key={session.id}
                icon="devices"
                title={name(session.client)}
                meta={
                  <span suppressHydrationWarning>
                    {[session.address, t("sessions.started", { date: date(session.created_at) }), session.last_seen_at ? t("sessions.seen", { date: relative(session.last_seen_at) }) : null]
                      .filter(Boolean)
                      .join(" · ")}
                  </span>
                }
                actions={
                  <Button variant="text" tone="danger" icon="logout" size="small" onClick={() => void close(session.id)}>
                    {t("sessions.close")}
                  </Button>
                }
              />
            ))}
          </RowList>
          {!all && items.length > SHOWN ? (
            <Box>
              <Button variant="text" icon="keyboard_arrow_down" onClick={() => setAll(true)}>
                {t("sessions.all", { n: items.length })}
              </Button>
            </Box>
          ) : null}
        </Stack>
      )}
      <ConfirmDialog
        open={asking}
        title={t("sessions.everywhere.title")}
        confirmLabel={t("sessions.everywhere")}
        cancelLabel={t("changes.discard")}
        tone="danger"
        busy={busy}
        onConfirm={() => void closeAll()}
        onClose={() => setAsking(false)}
      >
        {t("sessions.everywhere.lead")}
      </ConfirmDialog>
    </SectionCard>
  );
}
