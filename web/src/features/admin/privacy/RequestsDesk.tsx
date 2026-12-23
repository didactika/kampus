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
 * The privacy requests of the campus: every export and deletion people asked for, kept by kind and state in the
 * address, more of them read when asked for; a deletion that waits is decided here, and one may be opened on behalf of
 * someone.
 */

import Stack from "@mui/material/Stack";
import { useRouter } from "next/navigation";
import { useState } from "react";

import { Button, Row, RowList, SectionCard, SelectField, StatusBadge, TextField } from "@kampus/ui";

import { browserApi } from "../../../api/browser";
import type { Me } from "../../../api/types";
import { useI18n } from "../../../i18n/I18nProvider";
import { type Named, type PrivacyRequest, stateTone } from "../../privacy/types";
import { EmptyState } from "../../shell/EmptyState";
import { FormDialog } from "../../shell/FormDialog";
import { useAction } from "../../shell/useAction";
import { AccountPicker } from "../roles/AccountPicker";
import { DecisionDialog } from "./DecisionDialog";

/** A page of requests. */
export interface RequestsPage {
  readonly items: readonly Named<PrivacyRequest>[];
  readonly next: string | null;
}

/** The kinds and the states a request is kept by. */
export const KINDS = ["export", "deletion"] as const;
export const STATES = ["awaiting_approval", "pending", "held", "completed", "rejected", "failed", "expired"] as const;

/** The props of `RequestsDesk`. */
export interface RequestsDeskProps {
  readonly campus: string;
  readonly first: RequestsPage;
  readonly kind: string;
  readonly state: string;
  /** Whether the reader decides about deletions. */
  readonly decides: boolean;
}

/** `<RequestsDesk campus={campus} first={page} kind="" state="" decides />` */
export function RequestsDesk({ campus, first, kind, state, decides }: RequestsDeskProps) {
  const { t, day } = useI18n();
  const router = useRouter();
  const { busy, run } = useAction({ refresh: true });
  const [more, setMore] = useState<readonly Named<PrivacyRequest>[]>([]);
  const [next, setNext] = useState(first.next);
  const [deciding, setDeciding] = useState<Named<PrivacyRequest> | null>(null);
  const [asking, setAsking] = useState(false);
  const [draft, setDraft] = useState<{ readonly account: Me | null; readonly kind: string; readonly reason: string }>({ account: null, kind: "export", reason: "" });
  const requests = [...first.items, ...more.filter((request) => !first.items.some((known) => known.id === request.id))];

  const keep = (change: { readonly kind?: string; readonly state?: string }) => {
    const kept = Object.entries({ kind, state, ...change }).filter(([, value]) => value);
    router.replace(kept.length ? `?${new URLSearchParams(kept).toString()}` : "?", { scroll: false });
  };
  const read = () =>
    run(
      async () => {
        const page = await browserApi<RequestsPage>(`/privacy/campuses/${campus}/requests?${new URLSearchParams({ limit: "50", after: next ?? "", ...(kind ? { kind } : {}), ...(state ? { state } : {}) }).toString()}`);
        setMore((known) => [...known, ...page.items]);
        setNext(page.next);
      },
      { refresh: false },
    );
  const ask = () =>
    run(
      async () => {
        await browserApi("/privacy/requests", { method: "POST", body: { account: draft.account?.id, kind: draft.kind, reason: draft.reason.trim() || null } });
        setAsking(false);
        setDraft({ account: null, kind: "export", reason: "" });
      },
      { done: t("admin.privacy.asked"), words: { "privacy.deletion_open": t("privacy.deletion.open") } },
    );

  return (
    <SectionCard
      icon="inbox"
      title={t("admin.privacy.requests")}
      lead={t("admin.privacy.requests.lead")}
      actions={
        <Button variant="outlined" icon="add" onClick={() => setAsking(true)}>
          {t("admin.privacy.ask")}
        </Button>
      }
    >
      <Stack spacing={2}>
        <Stack direction={{ xs: "column", sm: "row" }} spacing={2}>
          <SelectField label={t("admin.privacy.kind")} width="short" value={kind} onChange={(value) => keep({ kind: value })} options={[{ value: "", label: t("admin.privacy.any") }, ...KINDS.map((k) => ({ value: k, label: t(`privacy.kind.${k}`) }))]} />
          <SelectField label={t("admin.privacy.state")} width="short" value={state} onChange={(value) => keep({ state: value })} options={[{ value: "", label: t("admin.privacy.any") }, ...STATES.map((s) => ({ value: s, label: t(`privacy.state.${s}`) }))]} />
        </Stack>
        {requests.length ? (
          <RowList label={t("admin.privacy.requests")}>
            {requests.map((request) => (
              <Row
                key={request.id}
                icon={request.kind === "export" ? "download" : "person_off"}
                title={request.name || t("messages.unnamed")}
                meta={
                  <Stack spacing={0.5}>
                    <Stack direction="row" spacing={1} sx={{ alignItems: "center", flexWrap: "wrap", rowGap: 0.5 }}>
                      <span>{t(`privacy.kind.${request.kind}`)}</span>
                      <span suppressHydrationWarning>{t("privacy.asked.on", { day: day(request.created_at) })}</span>
                      <StatusBadge label={t(`privacy.state.${request.state}`)} tone={stateTone(request.state)} />
                      {request.completed_at ? null : <span suppressHydrationWarning>{t("admin.privacy.due", { day: day(request.due_at) })}</span>}
                    </Stack>
                    {request.reason ? <span>{request.reason}</span> : null}
                  </Stack>
                }
                actions={
                  decides && request.state === "awaiting_approval" ? (
                    <Button variant="outlined" size="small" aria-label={t("admin.privacy.decide.of", { name: request.name })} onClick={() => setDeciding(request)}>
                      {t("admin.privacy.decide")}
                    </Button>
                  ) : undefined
                }
              />
            ))}
          </RowList>
        ) : (
          <EmptyState icon="inbox" message={t("admin.privacy.requests.none")} />
        )}
        {next ? (
          <div>
            <Button variant="text" busy={busy} onClick={() => void read()}>
              {t("admin.privacy.more")}
            </Button>
          </div>
        ) : null}
      </Stack>
      <DecisionDialog request={deciding} onClose={() => setDeciding(null)} />
      <FormDialog open={asking} title={t("admin.privacy.ask")} lead={t("admin.privacy.ask.lead")} submit={t("admin.privacy.ask.send")} icon="send" busy={busy} ready={draft.account !== null && (draft.kind === "export" || draft.reason.trim().length > 0)} onSubmit={() => void ask()} onClose={() => setAsking(false)}>
        <AccountPicker campus={campus} value={draft.account} onChange={(account) => setDraft({ ...draft, account })} />
        <SelectField label={t("admin.privacy.kind")} width="medium" value={draft.kind} onChange={(value) => setDraft({ ...draft, kind: value })} options={KINDS.map((k) => ({ value: k, label: t(`privacy.kind.${k}`) }))} />
        {draft.kind === "deletion" ? <TextField label={t("privacy.deletion.reason")} required multiline minRows={2} value={draft.reason} inputProps={{ maxLength: 2000 }} onChange={(event) => setDraft({ ...draft, reason: event.target.value })} /> : null}
      </FormDialog>
    </SectionCard>
  );
}
