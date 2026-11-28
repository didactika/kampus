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
 * The identifiers other systems give a record (an account, a category, a course), one per system: each listed with its
 * system and taken away, and one given in a small form; a system that gave one before has it replaced.
 */

import Stack from "@mui/material/Stack";
import Typography from "@mui/material/Typography";
import { useRouter } from "next/navigation";
import { useState } from "react";

import { Button, RowList, Row, SectionCard, TextField, useToast } from "@kampus/ui";

import { browserApi } from "../../api/browser";
import { ApiError } from "../../api/problem";
import { useI18n } from "../../i18n/I18nProvider";

/** An identifier a system gives a record. */
export interface Reference {
  readonly system: string;
  readonly external_id: string;
}

/** `<ReferencesEditor path="/courses/courses/1/references" references={references} />` */
export function ReferencesEditor({ path, references }: { readonly path: string; readonly references: readonly Reference[] }) {
  const { t } = useI18n();
  const router = useRouter();
  const toast = useToast();
  const [draft, setDraft] = useState({ system: "", id: "" });
  const [busy, setBusy] = useState(false);

  async function act(run: () => Promise<unknown>, done: string) {
    setBusy(true);
    try {
      await run();
      toast(done, "success");
      setDraft({ system: "", id: "" });
      router.refresh();
    } catch (error) {
      toast(error instanceof ApiError && error.status === 409 ? t("admin.references.taken") : t("error.generic"), "danger");
    } finally {
      setBusy(false);
    }
  }

  return (
    <SectionCard title={t("admin.references.title")} lead={t("admin.references.lead")}>
      <Stack spacing={2}>
        {references.length ? (
          <RowList label={t("admin.references.title")}>
            {references.map((reference) => (
              <Row
                key={reference.system}
                icon="link"
                title={reference.external_id}
                meta={reference.system}
                actions={
                  <Button variant="text" tone="danger" size="small" icon="link_off" busy={busy} onClick={() => void act(() => browserApi(`${path}/${encodeURIComponent(reference.system)}`, { method: "DELETE" }), t("admin.references.removed"))}>
                    {t("admin.references.remove")}
                  </Button>
                }
              />
            ))}
          </RowList>
        ) : (
          <Typography color="text.secondary">{t("admin.references.none")}</Typography>
        )}
        <Stack direction={{ xs: "column", sm: "row" }} spacing={1.5} sx={{ alignItems: { sm: "flex-end" } }}>
          <TextField label={t("admin.references.system")} hint={t("admin.references.system.hint")} width="short" value={draft.system} onChange={(event) => setDraft({ ...draft, system: event.target.value })} />
          <TextField label={t("admin.references.id")} width="medium" value={draft.id} onChange={(event) => setDraft({ ...draft, id: event.target.value })} />
          <Button
            variant="outlined"
            icon="add_link"
            busy={busy}
            disabled={!draft.system.trim() || !draft.id.trim()}
            onClick={() => void act(() => browserApi(`${path}/${encodeURIComponent(draft.system.trim())}`, { method: "PUT", body: { external_id: draft.id.trim() } }), t("admin.references.given"))}
          >
            {t("admin.references.give")}
          </Button>
        </Stack>
      </Stack>
    </SectionCard>
  );
}
