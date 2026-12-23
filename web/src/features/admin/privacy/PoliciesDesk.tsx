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
 * The policies of the campus: each in the version people accept now, read whole, and a new version published, which
 * everyone is asked to accept the next time they come in; and new policies.
 */

import Stack from "@mui/material/Stack";
import { useState } from "react";

import { Button, Row, RowList, SectionCard, TextField } from "@kampus/ui";

import { browserApi } from "../../../api/browser";
import { useI18n } from "../../../i18n/I18nProvider";
import { RichTextEditor } from "../../editor/LazyRichTextEditor";
import { PolicyDialog } from "../../privacy/PolicyDialog";
import type { Policy } from "../../privacy/types";
import { EmptyState } from "../../shell/EmptyState";
import { FormDialog } from "../../shell/FormDialog";
import { useAction } from "../../shell/useAction";
import { codeOf } from "../code";

/** What is being published: a new policy, or a version of the one with a code. */
interface Draft {
  readonly code: string | null;
  readonly title: string;
  readonly body: string;
}

/** `<PoliciesDesk policies={policies} />` */
export function PoliciesDesk({ policies }: { readonly policies: readonly Policy[] }) {
  const { t, day } = useI18n();
  const { busy, run, problems, forget } = useAction({ refresh: true });
  const [draft, setDraft] = useState<Draft | null>(null);
  const [reading, setReading] = useState<Policy | null>(null);
  const written = Boolean(draft?.title.trim() && draft.body.replace(/<[^>]*>/g, "").trim());

  const publish = (policy: Draft) =>
    run(
      async () => {
        await browserApi("/privacy/policies", { method: "POST", body: { code: policy.code ?? codeOf(policy.title), title: policy.title.trim(), body: policy.body } });
        setDraft(null);
      },
      { done: t("admin.privacy.policy.published") },
    );

  return (
    <SectionCard
      icon="policy"
      title={t("admin.privacy.policies")}
      lead={t("admin.privacy.policies.lead")}
      actions={
        <Button variant="filled" icon="add" onClick={() => setDraft({ code: null, title: "", body: "" })}>
          {t("admin.privacy.policy.add")}
        </Button>
      }
    >
      {policies.length ? (
        <RowList label={t("admin.privacy.policies")}>
          {policies.map((policy) => (
            <Row
              key={policy.id}
              icon="description"
              title={policy.title}
              meta={<span suppressHydrationWarning>{t("admin.privacy.policy.version", { n: policy.version, day: day(policy.published_at) })}</span>}
              actions={
                <Stack direction="row" spacing={0.5}>
                  <Button variant="text" size="small" aria-label={t("privacy.policy.read.of", { name: policy.title })} onClick={() => setReading(policy)}>
                    {t("privacy.policy.read")}
                  </Button>
                  <Button variant="text" size="small" icon="edit" aria-label={t("admin.privacy.policy.new.of", { name: policy.title })} onClick={() => setDraft({ code: policy.code, title: policy.title, body: policy.body })}>
                    {t("admin.privacy.policy.new")}
                  </Button>
                </Stack>
              }
            />
          ))}
        </RowList>
      ) : (
        <EmptyState icon="policy" message={t("admin.privacy.policies.none")} />
      )}
      <FormDialog open={draft !== null} title={draft?.code ? t("admin.privacy.policy.new") : t("admin.privacy.policy.add")} lead={t("admin.privacy.policy.lead")} submit={t("admin.privacy.policy.publish")} icon="publish" maxWidth="md" busy={busy} ready={written} onSubmit={() => draft && void publish(draft)} onClose={() => setDraft(null)}>
        <TextField label={t("admin.privacy.policy.title")} required autoFocus value={draft?.title ?? ""} inputProps={{ maxLength: 200 }} error={problems["title"]} onChange={(event) => (forget("title"), draft && setDraft({ ...draft, title: event.target.value }))} />
        <RichTextEditor label={t("admin.privacy.policy.body")} value={draft?.body ?? ""} onChange={(body) => setDraft((known) => (known ? { ...known, body } : known))} />
      </FormDialog>
      <PolicyDialog policy={reading} onClose={() => setReading(null)} />
    </SectionCard>
  );
}
