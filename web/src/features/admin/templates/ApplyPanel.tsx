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
 * How a page template applies: how many people or pages it reaches and how many of them were arranged on their own,
 * whether it imposes itself over those arrangements, applying it so they are put back to it, and a page previewed as
 * a person it reaches.
 */

import FormControlLabel from "@mui/material/FormControlLabel";
import Stack from "@mui/material/Stack";
import Switch from "@mui/material/Switch";
import Typography from "@mui/material/Typography";
import { useRouter } from "next/navigation";
import { useState } from "react";

import { Button, ConfirmDialog, SectionCard } from "@kampus/ui";

import { browserApi } from "../../../api/browser";
import type { Layout, Me } from "../../../api/types";
import { useI18n } from "../../../i18n/I18nProvider";
import { saved } from "../../layouts/arrangement";
import { useAction } from "../../shell/useAction";
import { AccountPicker } from "../roles/AccountPicker";
import type { Reach, TemplateView } from "./types";

/** The props of `ApplyPanel`. */
export interface ApplyPanelProps {
  readonly campus: string;
  readonly template: TemplateView;
  readonly reach: Reach;
  /** Whether the template arranges a personal page, previewed as a person. */
  readonly personal: boolean;
}

/** `<ApplyPanel campus={campus} template={template} reach={reach} personal />` */
export function ApplyPanel({ campus, template, reach, personal }: ApplyPanelProps) {
  const { t } = useI18n();
  const router = useRouter();
  const { busy, run } = useAction({ refresh: true });
  const [applying, setApplying] = useState(false);
  const [person, setPerson] = useState<Me | null>(null);

  /** Imposes the template over own arrangements, or lets them win again. */
  const impose = (locked: boolean) =>
    run(
      async () => {
        const address = `/customise/templates/${template.id}/layout`;
        const layout = await browserApi<Layout>(address);
        await browserApi(address, { method: "PUT", body: { locked, placements: layout.placements.filter((p) => !p.held).map(saved) } });
      },
      { done: locked ? t("admin.templates.imposed") : t("admin.templates.freed") },
    );

  const apply = () =>
    run(
      async () => {
        await browserApi(`/customise/templates/${template.id}/apply`, { method: "POST" });
        setApplying(false);
      },
      { done: t("admin.templates.applying") },
    );

  return (
    <Stack spacing={2.5}>
      <SectionCard icon="groups" title={t("admin.templates.reach")} lead={t(personal ? "admin.templates.reach.people" : "admin.templates.reach.pages", { n: reach.reached, own: reach.own })}>
        <Stack spacing={2}>
          <FormControlLabel control={<Switch checked={template.locked} disabled={busy} onChange={(event) => void impose(event.target.checked)} />} label={t("admin.templates.impose")} />
          <Typography variant="body2" color="text.secondary">
            {t("admin.templates.impose.hint")}
          </Typography>
          <Stack direction="row">
            <Button variant="outlined" tone="danger" icon="restart_alt" disabled={busy || reach.own === 0} onClick={() => setApplying(true)}>
              {t("admin.templates.apply")}
            </Button>
          </Stack>
        </Stack>
      </SectionCard>
      {personal ? (
        <SectionCard icon="visibility" title={t("admin.templates.preview")} lead={t("admin.templates.preview.lead")}>
          <Stack spacing={1.5}>
            <AccountPicker campus={campus} value={person} onChange={setPerson} />
            {person ? (
              <Stack direction="row">
                <Button variant="filled" icon="visibility" onClick={() => router.push(`/admin/appearance/templates/${template.id}/preview?for=${person.id}`)}>
                  {t("admin.templates.preview.open")}
                </Button>
              </Stack>
            ) : null}
          </Stack>
        </SectionCard>
      ) : null}
      <ConfirmDialog open={applying} title={t("admin.templates.apply")} confirmLabel={t("admin.templates.apply")} cancelLabel={t("action.cancel")} tone="danger" busy={busy} onClose={() => setApplying(false)} onConfirm={() => void apply()}>
        {t(personal ? "admin.templates.apply.lead.people" : "admin.templates.apply.lead.pages", { n: reach.own })}
      </ConfirmDialog>
    </Stack>
  );
}
