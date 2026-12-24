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
// @package   web/src
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

"use client";

/**
 * The publishers whose packages the campus takes: each with the key that proves a package is theirs. One is trusted by
 * its name and its key, and no more when it is taken off, which leaves its plugins as they are.
 */

import Stack from "@mui/material/Stack";
import { useState } from "react";

import { Button, ConfirmDialog, Row, RowList, SectionCard, TextField } from "@kampus/ui";

import { browserApi } from "../../../api/browser";
import type { Publisher } from "../../../api/types";
import { useI18n } from "../../../i18n/I18nProvider";
import { StepUpProvider, useStepUp } from "../../account/StepUp";
import { EmptyState } from "../../shell/EmptyState";
import { FormDialog } from "../../shell/FormDialog";
import { PageHeader } from "../../shell/PageHeader";
import { useAction } from "../../shell/useAction";
import { Technical } from "../system/Technical";

/** `<Publishers publishers={publishers} />` */
export function Publishers({ publishers }: { readonly publishers: readonly Publisher[] }) {
  return (
    <StepUpProvider>
      <Desk publishers={publishers} />
    </StepUpProvider>
  );
}

/** Nothing written. */
const EMPTY = { name: "", key: "" };

/** The page inside what it needs around. */
function Desk({ publishers }: { readonly publishers: readonly Publisher[] }) {
  const { t, calendarDay } = useI18n();
  const guard = useStepUp();
  const { busy, run, problems, forget } = useAction({ refresh: true, words: { "plugins.key_known": t("plugins.publishers.known"), "plugins.publisher_invalid": t("plugins.publishers.invalid") } });
  const [draft, setDraft] = useState<typeof EMPTY | null>(null);
  const [leaving, setLeaving] = useState<Publisher | null>(null);
  const written = draft ?? EMPTY;

  const trust = () =>
    run(
      async () => {
        await guard(() => browserApi("/plugins/publishers", { method: "POST", body: { name: written.name.trim(), key: written.key.trim() } }));
        setDraft(null);
      },
      { done: t("plugins.publishers.added") },
    );
  const distrust = () =>
    leaving &&
    run(() => browserApi(`/plugins/publishers/${leaving.id}`, { method: "DELETE" }), { done: t("plugins.publishers.removed") }).finally(() => setLeaving(null));

  return (
    <Stack spacing={2.5}>
      <PageHeader
        title={t("admin.page.publishers")}
        lead={t("admin.page.publishers.lead")}
        actions={
          <Button variant="filled" icon="add" onClick={() => setDraft(EMPTY)}>
            {t("plugins.publishers.trust")}
          </Button>
        }
      />
      <SectionCard title={t("plugins.publishers.list")}>
        {publishers.length ? (
          <RowList label={t("plugins.publishers.list")}>
            {publishers.map((publisher) => (
              <Row
                key={publisher.id}
                icon="verified"
                title={publisher.name}
                meta={
                  <Stack spacing={0.25}>
                    <span>{t("plugins.publishers.since", { day: calendarDay(publisher.added_at) })}</span>
                    <Technical label={t("plugins.publishers.key")} text={publisher.key} />
                  </Stack>
                }
                actions={
                  <Button variant="text" tone="danger" size="small" aria-label={t("plugins.publishers.remove.of", { name: publisher.name })} onClick={() => setLeaving(publisher)}>
                    {t("plugins.publishers.remove")}
                  </Button>
                }
              />
            ))}
          </RowList>
        ) : (
          <EmptyState icon="verified" message={t("plugins.publishers.none")} />
        )}
      </SectionCard>
      <FormDialog open={draft !== null} title={t("plugins.publishers.trust")} lead={t("plugins.publishers.trust.lead")} submit={t("plugins.publishers.trust.do")} busy={busy} ready={Boolean(written.name.trim() && written.key.trim())} onSubmit={() => void trust()} onClose={() => setDraft(null)}>
        <TextField label={t("plugins.publishers.name")} hint={t("plugins.publishers.name.hint")} required autoFocus width="medium" autoComplete="off" value={written.name} error={problems["name"] && t("plugins.publishers.name.wrong")} onChange={(event) => (forget("name"), setDraft({ ...written, name: event.target.value }))} />
        <TextField label={t("plugins.publishers.key")} hint={t("plugins.publishers.key.hint")} required width="long" autoComplete="off" value={written.key} error={problems["key"] && t("plugins.publishers.key.wrong")} onChange={(event) => (forget("key"), setDraft({ ...written, key: event.target.value }))} />
      </FormDialog>
      <ConfirmDialog open={leaving !== null} title={t("plugins.publishers.remove.title", { name: leaving?.name ?? "" })} confirmLabel={t("plugins.publishers.remove")} cancelLabel={t("action.cancel")} busy={busy} onClose={() => setLeaving(null)} onConfirm={() => void distrust()}>
        {t("plugins.publishers.remove.lead")}
      </ConfirmDialog>
    </Stack>
  );
}
