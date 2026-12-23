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

/** The legal holds of the campus: each keeps the data of a person, or of everyone, from being deleted until it ends or is released. */

import Stack from "@mui/material/Stack";
import { useState } from "react";

import { Button, ConfirmDialog, Row, RowList, SectionCard, SelectField, StatusBadge, TextField } from "@kampus/ui";

import { browserApi } from "../../../api/browser";
import type { Me } from "../../../api/types";
import { useI18n } from "../../../i18n/I18nProvider";
import { dayEnd } from "../../../i18n/moments";
import type { Hold, Named } from "../../privacy/types";
import { EmptyState } from "../../shell/EmptyState";
import { FormDialog } from "../../shell/FormDialog";
import { useAction } from "../../shell/useAction";
import { AccountPicker } from "../roles/AccountPicker";

/** An empty form. */
const EMPTY = { whole: false, account: null as Me | null, reason: "", until: "" };

/** `<HoldsDesk campus={campus} holds={holds} />` */
export function HoldsDesk({ campus, holds }: { readonly campus: string; readonly holds: readonly Named<Hold>[] }) {
  const { t, day } = useI18n();
  const { busy, run, problems, forget } = useAction({ refresh: true });
  const [draft, setDraft] = useState<typeof EMPTY | null>(null);
  const [releasing, setReleasing] = useState<Named<Hold> | null>(null);
  const about = (hold: Named<Hold>) => (hold.account ? hold.name || t("messages.unnamed") : t("admin.privacy.hold.campus"));

  const place = (hold: typeof EMPTY) =>
    run(
      async () => {
        await browserApi("/privacy/holds", { method: "POST", body: { account: hold.whole ? null : hold.account?.id, reason: hold.reason.trim(), until: hold.until ? dayEnd(hold.until) : null } });
        setDraft(null);
      },
      { done: t("admin.privacy.hold.placed") },
    );
  const release = (hold: Hold) =>
    run(
      async () => {
        await browserApi(`/privacy/holds/${hold.id}/release`, { method: "POST" });
        setReleasing(null);
      },
      { done: t("admin.privacy.hold.released") },
    );
  const active = (hold: Hold) => !hold.released_at && !(hold.until && new Date(hold.until).getTime() < Date.now());

  return (
    <SectionCard
      icon="gavel"
      title={t("admin.privacy.holds")}
      lead={t("admin.privacy.holds.lead")}
      actions={
        <Button variant="filled" icon="add" onClick={() => setDraft(EMPTY)}>
          {t("admin.privacy.hold.place")}
        </Button>
      }
    >
      {holds.length ? (
        <RowList label={t("admin.privacy.holds")}>
          {holds.map((hold) => (
            <Row
              key={hold.id}
              icon="gavel"
              title={about(hold)}
              meta={
                <Stack spacing={0.5}>
                  <span>{hold.reason}</span>
                  <Stack direction="row" spacing={1} sx={{ alignItems: "center", flexWrap: "wrap", rowGap: 0.5 }}>
                    <StatusBadge label={hold.released_at ? t("admin.privacy.hold.state.released") : active(hold) ? t("admin.privacy.hold.state.active") : t("admin.privacy.hold.state.ended")} tone={active(hold) ? "warning" : "neutral"} />
                    <span suppressHydrationWarning>{t("admin.privacy.hold.since", { day: day(hold.created_at) })}</span>
                    {hold.until ? <span suppressHydrationWarning>{t("privacy.until", { day: day(hold.until) })}</span> : null}
                  </Stack>
                </Stack>
              }
              actions={
                active(hold) ? (
                  <Button variant="text" size="small" aria-label={t("admin.privacy.hold.release.of", { name: about(hold) })} onClick={() => setReleasing(hold)}>
                    {t("admin.privacy.hold.release")}
                  </Button>
                ) : undefined
              }
            />
          ))}
        </RowList>
      ) : (
        <EmptyState icon="gavel" message={t("admin.privacy.holds.none")} />
      )}
      <FormDialog open={draft !== null} title={t("admin.privacy.hold.place")} lead={t("admin.privacy.hold.place.lead")} submit={t("admin.privacy.hold.place")} icon="gavel" busy={busy} ready={Boolean(draft?.reason.trim() && (draft.whole || draft.account))} onSubmit={() => draft && void place(draft)} onClose={() => setDraft(null)}>
        <SelectField
          label={t("admin.privacy.hold.about")}
          width="medium"
          value={draft?.whole ? "campus" : "person"}
          onChange={(value) => draft && setDraft({ ...draft, whole: value === "campus" })}
          options={[
            { value: "person", label: t("admin.privacy.hold.person") },
            { value: "campus", label: t("admin.privacy.hold.campus") },
          ]}
        />
        {draft && !draft.whole ? <AccountPicker campus={campus} value={draft.account} onChange={(account) => setDraft({ ...draft, account })} /> : null}
        <TextField label={t("admin.privacy.hold.reason")} required multiline minRows={2} value={draft?.reason ?? ""} inputProps={{ maxLength: 2000 }} error={problems["reason"]} onChange={(event) => (forget("reason"), draft && setDraft({ ...draft, reason: event.target.value }))} />
        <TextField label={t("admin.privacy.hold.until")} hint={t("admin.privacy.hold.until.hint")} type="date" width="short" value={draft?.until ?? ""} onChange={(event) => draft && setDraft({ ...draft, until: event.target.value })} />
      </FormDialog>
      <ConfirmDialog open={releasing !== null} title={t("admin.privacy.hold.release")} confirmLabel={t("admin.privacy.hold.release")} cancelLabel={t("action.cancel")} busy={busy} onClose={() => setReleasing(null)} onConfirm={() => releasing && void release(releasing)}>
        {releasing ? t("admin.privacy.hold.release.lead", { name: about(releasing) }) : null}
      </ConfirmDialog>
    </SectionCard>
  );
}
