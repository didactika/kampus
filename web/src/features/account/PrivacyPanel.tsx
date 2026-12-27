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
 * The personal data of the person: the copies they asked for and can download while they last, asking for the deletion
 * of the account, and the policies of the campus with when they accepted each.
 */

import Stack from "@mui/material/Stack";
import Typography from "@mui/material/Typography";
import { useState } from "react";

import { Button, Row, RowList, SectionCard, StatusBadge, TextField } from "@kampus/ui";

import { browserApi } from "../../api/browser";
import { useI18n } from "../../i18n/I18nProvider";
import { downloadText } from "../files/download";
import { PolicyDialog } from "../privacy/PolicyDialog";
import { type Policy, type PrivacyRequest, stateTone } from "../privacy/types";
import { FormDialog } from "../shell/FormDialog";
import { useAction } from "../shell/useAction";
import { ShownOnline } from "./ShownOnline";

/** The states of a request that is still being answered. */
const OPEN: readonly string[] = ["pending", "awaiting_approval", "held"];

/** The props of `PrivacyPanel`. */
export interface PrivacyPanelProps {
  readonly me: string;
  readonly requests: readonly PrivacyRequest[];
  readonly policies: readonly Policy[];
  /** Whether they are told among the people online; nothing where the campus does not tell who is. */
  readonly online?: boolean | undefined;
}

/** `<PrivacyPanel me={account.id} requests={requests} policies={policies} online={true} />` */
export function PrivacyPanel({ me, requests, policies, online }: PrivacyPanelProps) {
  const { t, day } = useI18n();
  const { busy, run, problems, forget } = useAction({ refresh: true });
  const [reason, setReason] = useState<string | null>(null);
  const [reading, setReading] = useState<Policy | null>(null);
  const mine = requests.filter((request) => request.account === me);
  const open = (kind: string) => mine.some((request) => request.kind === kind && OPEN.includes(request.state));

  const ask = (body: { readonly kind: "export" | "deletion"; readonly reason?: string }) =>
    run(
      async () => {
        await browserApi("/privacy/requests", { method: "POST", body });
        setReason(null);
      },
      { done: t(`privacy.asked.${body.kind}`), words: { "privacy.deletion_open": t("privacy.deletion.open") } },
    );
  const download = (request: PrivacyRequest) => run(async () => downloadText(`kampus-data-${request.created_at.slice(0, 10)}.json`, JSON.stringify(await browserApi<unknown>(`/privacy/requests/${request.id}/package`), null, 2), "application/json"));

  return (
    <Stack spacing={3}>
      <SectionCard
        icon="shield_person"
        title={t("privacy.data")}
        lead={t("privacy.data.lead")}
        actions={
          <>
            <Button variant="outlined" icon="download" busy={busy} disabled={open("export")} onClick={() => void ask({ kind: "export" })}>
              {t("privacy.export.ask")}
            </Button>
            <Button variant="text" tone="danger" icon="person_off" disabled={busy || open("deletion")} onClick={() => setReason("")}>
              {t("privacy.deletion.ask")}
            </Button>
          </>
        }
      >
        {mine.length ? (
          <RowList label={t("privacy.requests")}>
            {mine.map((request) => {
              const ready = request.kind === "export" && request.state === "completed";
              return (
                <Row
                  key={request.id}
                  icon={request.kind === "export" ? "download" : "person_off"}
                  title={t(`privacy.kind.${request.kind}`)}
                  meta={
                    <Stack spacing={0.5}>
                      <Stack direction="row" spacing={1} sx={{ alignItems: "center", flexWrap: "wrap", rowGap: 0.5 }}>
                        <span suppressHydrationWarning>{t("privacy.asked.on", { day: day(request.created_at) })}</span>
                        <StatusBadge label={t(`privacy.state.${request.state}`)} tone={stateTone(request.state)} />
                        {ready && request.expires_at ? <span suppressHydrationWarning>{t("privacy.until", { day: day(request.expires_at) })}</span> : null}
                      </Stack>
                      {request.decision_reason ? <span>{t("privacy.rejected.because", { reason: request.decision_reason })}</span> : null}
                    </Stack>
                  }
                  actions={
                    ready ? (
                      <Button variant="text" size="small" icon="download" disabled={busy} onClick={() => void download(request)}>
                        {t("privacy.download")}
                      </Button>
                    ) : undefined
                  }
                />
              );
            })}
          </RowList>
        ) : (
          <Typography color="text.secondary">{t("privacy.requests.none")}</Typography>
        )}
      </SectionCard>
      {online === undefined ? null : <ShownOnline shown={online} />}
      {policies.length ? (
        <SectionCard icon="verified" title={t("privacy.policies")} lead={t("privacy.policies.lead")}>
          <RowList label={t("privacy.policies")}>
            {policies.map((policy) => (
              <Row
                key={policy.id}
                icon="description"
                title={policy.title}
                meta={<span suppressHydrationWarning>{policy.accepted_at ? t("privacy.policy.accepted", { n: policy.version, day: day(policy.accepted_at) }) : t("privacy.policy.pending", { n: policy.version })}</span>}
                actions={
                  <Button variant="text" size="small" aria-label={t("privacy.policy.read.of", { name: policy.title })} onClick={() => setReading(policy)}>
                    {t("privacy.policy.read")}
                  </Button>
                }
              />
            ))}
          </RowList>
        </SectionCard>
      ) : null}
      <FormDialog
        open={reason !== null}
        title={t("privacy.deletion.ask")}
        lead={t("privacy.deletion.lead")}
        submit={t("privacy.deletion.send")}
        icon="person_off"
        busy={busy}
        ready={Boolean(reason?.trim())}
        onSubmit={() => void ask({ kind: "deletion", reason: reason?.trim() ?? "" })}
        onClose={() => setReason(null)}
      >
        <TextField label={t("privacy.deletion.reason")} hint={t("privacy.deletion.reason.hint")} required autoFocus multiline minRows={3} value={reason ?? ""} inputProps={{ maxLength: 2000 }} error={problems["reason"]} onChange={(event) => (forget("reason"), setReason(event.target.value))} />
      </FormDialog>
      <PolicyDialog policy={reading} onClose={() => setReading(null)} />
    </Stack>
  );
}
