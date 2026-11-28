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
 * Invites several people at once: their emails written or pasted one per line (or separated by commas), or read from a
 * file; the list is checked before sending, each invitation is sent on its own with the progress shown, and what could
 * not be sent says why.
 */

import Alert from "@mui/material/Alert";
import Dialog from "@mui/material/Dialog";
import DialogActions from "@mui/material/DialogActions";
import DialogContent from "@mui/material/DialogContent";
import DialogTitle from "@mui/material/DialogTitle";
import LinearProgress from "@mui/material/LinearProgress";
import Stack from "@mui/material/Stack";
import Typography from "@mui/material/Typography";
import { useMemo, useState } from "react";

import { Button, RowList, Row, StatusBadge, TextField, useToast } from "@kampus/ui";

import { browserApi } from "../../../api/browser";
import { ApiError } from "../../../api/problem";
import { useI18n } from "../../../i18n/I18nProvider";
import { MOST_INVITED, inviteesOf } from "./invitees";

/** How many invitations are sent at the same time. */
const AT_ONCE = 4;

/** What happened to the invitation of one email. */
interface Outcome {
  readonly email: string;
  readonly problem: string | null;
}

/** `<InviteManyDialog campus={campus} open={open} onClose={close} onDone={refresh} />` */
export function InviteManyDialog({ campus, open, onClose, onDone }: { readonly campus: string; readonly open: boolean; readonly onClose: () => void; readonly onDone: () => void }) {
  const { t, number } = useI18n();
  const toast = useToast();
  const [text, setText] = useState("");
  const [sent, setSent] = useState(0);
  const [busy, setBusy] = useState(false);
  const [outcomes, setOutcomes] = useState<readonly Outcome[] | null>(null);
  const list = useMemo(() => inviteesOf(text), [text]);
  const tooMany = list.emails.length > MOST_INVITED;

  const close = () => {
    if (busy) return;
    setText("");
    setOutcomes(null);
    setSent(0);
    onClose();
  };

  async function read(file: File) {
    try {
      const content = (await file.text()).trim();
      setText((current) => [current.trim(), content].filter(Boolean).join("\n"));
    } catch {
      toast(t("error.generic"), "danger");
    }
  }

  async function send() {
    setBusy(true);
    setSent(0);
    const emails = [...list.emails];
    const done: Outcome[] = [];
    const next = async (): Promise<void> => {
      const email = emails.shift();
      if (email === undefined) return;
      try {
        await browserApi(`/identity/campuses/${campus}/accounts`, { method: "POST", body: { email } });
        done.push({ email, problem: null });
      } catch (error) {
        done.push({ email, problem: error instanceof ApiError && error.status === 409 ? "exists" : "failed" });
      }
      setSent((n) => n + 1);
      return next();
    };
    await Promise.all(Array.from({ length: Math.min(AT_ONCE, emails.length) }, () => next()));
    setBusy(false);
    setOutcomes(done);
    const failed = done.filter((o) => o.problem).length;
    toast(failed ? t("admin.people.many.partial", { n: failed }) : t("admin.people.many.done", { n: done.length }), failed ? "danger" : "success");
    onDone();
  }

  const failures = outcomes?.filter((o) => o.problem) ?? [];
  return (
    <Dialog open={open} onClose={close} fullWidth maxWidth="sm">
      <DialogTitle>{t("admin.people.many")}</DialogTitle>
      <DialogContent>
        {outcomes ? (
          <Stack spacing={2}>
            <Alert severity={failures.length ? "warning" : "success"}>
              {t("admin.people.many.result", { sent: number(outcomes.length - failures.length), n: outcomes.length })}
            </Alert>
            {failures.length ? (
              <RowList label={t("admin.people.many.failures")}>
                {failures.map((o) => (
                  <Row key={o.email} icon="mail" title={o.email} actions={<StatusBadge label={t(`admin.people.many.problem.${o.problem}`)} tone={o.problem === "exists" ? "neutral" : "danger"} />} />
                ))}
              </RowList>
            ) : null}
          </Stack>
        ) : (
          <Stack spacing={2} sx={{ pt: 1 }}>
            <Typography variant="body2" color="text.secondary">
              {t("admin.people.many.lead", { n: MOST_INVITED })}
            </Typography>
            <TextField label={t("admin.people.many.emails")} multiline minRows={6} maxRows={12} value={text} disabled={busy} onChange={(event) => setText(event.target.value)} />
            <Stack direction="row" spacing={1} sx={{ alignItems: "center", flexWrap: "wrap", rowGap: 1 }}>
              <Button variant="outlined" icon="upload_file" component="label" disabled={busy}>
                {t("admin.people.many.file")}
                <input hidden type="file" accept=".csv,.txt,text/csv,text/plain" onChange={(event) => event.target.files?.[0] && void read(event.target.files[0])} />
              </Button>
              <Typography variant="body2" color="text.secondary">
                {t("admin.people.many.count", { n: list.emails.length })}
              </Typography>
            </Stack>
            {list.invalid.length ? <Alert severity="warning">{t("admin.people.many.invalid", { n: list.invalid.length, first: list.invalid.slice(0, 3).join(", ") })}</Alert> : null}
            {tooMany ? <Alert severity="error">{t("admin.people.many.toomany", { n: MOST_INVITED })}</Alert> : null}
            {busy ? (
              <Stack spacing={0.5}>
                <LinearProgress variant="determinate" value={(sent / Math.max(list.emails.length, 1)) * 100} aria-label={t("admin.people.many.progress")} />
                <Typography variant="caption" color="text.secondary" aria-live="polite">
                  {t("admin.people.many.sending", { sent, n: list.emails.length })}
                </Typography>
              </Stack>
            ) : null}
          </Stack>
        )}
      </DialogContent>
      <DialogActions>
        {outcomes ? (
          <Button variant="filled" onClick={close}>
            {t("admin.people.many.close")}
          </Button>
        ) : (
          <>
            <Button variant="text" disabled={busy} onClick={close}>
              {t("changes.discard")}
            </Button>
            <Button variant="filled" icon="send" busy={busy} disabled={!list.emails.length || tooMany} onClick={() => void send()}>
              {t("admin.people.many.send", { n: list.emails.length })}
            </Button>
          </>
        )}
      </DialogActions>
    </Dialog>
  );
}
