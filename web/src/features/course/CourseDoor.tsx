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
 * The door of a course for someone who does not take part in it: what they must complete first, and each way in they
 * may take by themselves with what it asks (a key, the approval of a teacher, waiting until it opens). A request that
 * waits for a decision is told, and may be withdrawn.
 */

import Alert from "@mui/material/Alert";
import Box from "@mui/material/Box";
import Link from "@mui/material/Link";
import Stack from "@mui/material/Stack";
import Typography from "@mui/material/Typography";
import NextLink from "next/link";
import { useState } from "react";

import type { Schema } from "@kampus/sdk";
import { Button, Row, RowList, SectionCard, TextField } from "@kampus/ui";

import { browserApi } from "../../api/browser";
import { useI18n } from "../../i18n/I18nProvider";
import { FormDialog } from "../shell/FormDialog";
import { useAction } from "../shell/useAction";

/** What a person finds at the door of a course. */
export type Door = Schema<"Door">;
/** A way into a course. */
type WayIn = Schema<"WayIn">;

/** The door of a course that tells no way in. */
const CLOSED: Door = { enrolled: false, guest: null, missing: [], request: null, ways: [] };

/** The props of `CourseDoor`. */
export interface CourseDoorProps {
  /** What the server tells of it, or nothing when enrolling is not offered here. */
  readonly door: Door | null;
  /** Whether the person reads the course as a guest, below its door. */
  readonly reading?: boolean;
}

/** `<CourseDoor door={door} />` */
export function CourseDoor({ door: told, reading = false }: CourseDoorProps) {
  const door = told ?? CLOSED;
  const { t, date, day } = useI18n();
  const { busy, run, problems, forget } = useAction({ refresh: true });
  const [taking, setTaking] = useState<WayIn | null>(null);
  const [key, setKey] = useState("");
  const [message, setMessage] = useState("");
  if (door.enrolled) return null;
  const offered = Boolean(door.request) || door.ways.length > 0;
  const opens = door.guest?.state === "not_yet" ? door.guest.opens_at : null;

  const enter = (way: WayIn) =>
    run(
      async () => {
        await browserApi(`/enrol/enrolment-instances/${way.instance}/self`, { method: "POST", body: { key: key.trim() || null, message: message.trim() || null } });
        setTaking(null);
        setKey("");
        setMessage("");
      },
      {
        done: way.needs_approval ? t("door.requested") : t("door.entered"),
        words: { "enrol.key_wrong": t("door.key.wrong"), "enrol.instance_full": t("door.full"), "enrol.instance_closed": t("door.closed"), "enrol.already_enrolled": t("door.already"), "enrol.request_pending": t("door.already.asked"), "enrol.key_throttled": t("door.key.throttled") },
      },
    );
  const withdraw = () => run(() => browserApi(`/enrol/enrolment-requests/${door.request}`, { method: "DELETE" }), { done: t("door.withdrawn") });
  const start = (way: WayIn) => (way.needs_key || way.needs_approval ? setTaking(way) : void enter(way));
  const asks = (way: WayIn) =>
    [
      way.state === "not_yet" && way.opens_at ? t("door.opens", { when: date(way.opens_at) }) : null,
      way.state === "full" ? t("door.full") : null,
      way.needs_key ? t("door.needs.key") : null,
      way.needs_approval ? t("door.needs.approval") : null,
      way.closes_at ? t("door.closes", { when: date(way.closes_at) }) : null,
      way.days ? t("door.days", { n: way.days }) : null,
    ]
      .filter(Boolean)
      .join(" · ") || t("door.free");

  return (
    <Box sx={{ mb: 3 }}>
    <SectionCard icon="login" title={t("door.title")} lead={reading ? t("door.guest.reading") : t("door.lead")}>
      <Stack spacing={2}>
        {door.request ? (
          <Alert
            severity="info"
            action={
              <Button variant="text" disabled={busy} onClick={() => void withdraw()}>
                {t("door.withdraw")}
              </Button>
            }
          >
            {t("door.waiting")}
          </Alert>
        ) : door.missing.length ? (
          <Alert severity="warning">
            {t("door.missing")}
            <Stack component="ul" sx={{ m: 0, mt: 0.5, pl: 2.5 }}>
              {door.missing.map((course) => (
                <li key={course.course}>
                  <Link component={NextLink} href={`/courses/${course.course}`}>
                    {course.name}
                  </Link>
                </li>
              ))}
            </Stack>
          </Alert>
        ) : !offered ? (
          <Typography color="text.secondary">{t("door.none")}</Typography>
        ) : (
          <RowList label={t("door.title")}>
            {door.ways.map((way) => (
              <Row
                key={way.instance}
                icon={way.needs_key ? "key" : way.needs_approval ? "how_to_reg" : "login"}
                title={way.name}
                meta={<span suppressHydrationWarning>{asks(way)}</span>}
                actions={
                  <Button variant="filled" size="small" busy={busy && taking === null} disabled={way.state !== "open"} aria-label={t("door.enter.by", { name: way.name })} onClick={() => start(way)}>
                    {way.needs_approval ? t("door.ask") : t("door.enter")}
                  </Button>
                }
              />
            ))}
          </RowList>
        )}
        {opens ? (
          <Typography variant="body2" color="text.secondary" suppressHydrationWarning>
            {t("door.guest.opens", { when: date(opens) })}
          </Typography>
        ) : null}
      </Stack>
      <FormDialog open={taking !== null} title={taking?.name ?? ""} submit={taking?.needs_approval ? t("door.ask") : t("door.enter")} icon="login" maxWidth="xs" busy={busy} ready={!taking?.needs_key || key.trim().length > 0} onSubmit={() => taking && void enter(taking)} onClose={() => setTaking(null)}>
        {taking?.needs_key ? <TextField label={t("door.key")} hint={t("door.key.hint")} required autoFocus autoComplete="off" value={key} error={problems["key"]} onChange={(event) => (forget("key"), setKey(event.target.value))} /> : null}
        {taking?.needs_approval ? <TextField label={t("door.message")} hint={t("door.message.hint")} multiline minRows={3} value={message} inputProps={{ maxLength: 1000 }} onChange={(event) => setMessage(event.target.value)} /> : null}
        {taking?.closes_at ? (
          <Typography variant="body2" color="text.secondary" suppressHydrationWarning>
            {t("door.closes", { when: day(taking.closes_at) })}
          </Typography>
        ) : null}
      </FormDialog>
    </SectionCard>
    </Box>
  );
}
