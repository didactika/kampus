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

/** A section added with its name, or the settings of one: its name, its summary, whether it is shown and who may open it. */

import FormControlLabel from "@mui/material/FormControlLabel";
import Switch from "@mui/material/Switch";
import Typography from "@mui/material/Typography";
import { useEffect, useState } from "react";

import { TextField } from "@kampus/ui";

import { browserApi } from "../../../api/browser";
import type { Section } from "../../../api/types";
import { useI18n } from "../../../i18n/I18nProvider";
import { FormDialog } from "../../shell/FormDialog";
import { useAction } from "../../shell/useAction";
import { AccessFields } from "./AccessFields";
import { addSection, saveSection } from "./builder-api";
import type { Referable } from "./ConditionsEditor";
import { type Access, conditionsOf } from "./conditions";

/** What the dialog is for: a new section, under another or at the top, or the settings of one. */
export interface SectionAsked {
  readonly section: Section | null;
  readonly parent: string | null;
}

/** The props of `SectionDialog`. */
export interface SectionDialogProps {
  readonly course: string;
  /** What it is for; closed without it. */
  readonly asked: SectionAsked | null;
  /** What its conditions may refer to. */
  readonly refer: Referable;
  readonly onClose: () => void;
}

/** `<SectionDialog course={id} asked={{ section: null, parent: null }} refer={refer} onClose={close} />` */
export function SectionDialog({ course, asked, refer, onClose }: SectionDialogProps) {
  const { t } = useI18n();
  const { busy, run, problems, forget } = useAction({ refresh: true, otherwise: t("builder.failed") });
  const [draft, setDraft] = useState({ title: "", summary: "", shown: true });
  /** What was changed of who may open it. */
  const [access, setAccess] = useState<Access | null>(null);
  const section = asked?.section ?? null;
  useEffect(() => {
    if (!asked) return;
    setAccess(null);
    setDraft({ title: asked.section?.title ?? "", summary: asked.section?.summary ?? "", shown: asked.section?.visibility.mode !== "hidden" });
  }, [asked]);

  const save = () =>
    asked &&
    run(
      async () => {
        if (!section) await addSection(course, draft.title.trim(), asked.parent);
        else {
          // The access goes first: a section saved has a new version, and another try would find it changed.
          const conditions = conditionsOf(access);
          if (conditions !== undefined) await browserApi(`/activities/sections/${section.id}/conditions`, { method: "PUT", body: conditions });
          await saveSection(section, { title: draft.title.trim() || null, summary: draft.summary.trim() || null, shown: draft.shown });
        }
        onClose();
      },
      { done: section ? t("builder.section.saved") : t("builder.section.added") },
    );

  return (
    <FormDialog
      open={asked !== null}
      title={section ? t("builder.section.edit") : asked?.parent ? t("builder.section.sub") : t("builder.section.add")}
      maxWidth={section ? "md" : "sm"}
      submit={section ? t("builder.save") : t("builder.section.create")}
      busy={busy}
      ready={Boolean(draft.title.trim())}
      onSubmit={() => void save()}
      onClose={onClose}
    >
      <TextField label={t("builder.section.title")} required autoFocus width="long" value={draft.title} error={problems["title"]} onChange={(event) => (forget("title"), setDraft({ ...draft, title: event.target.value }))} />
      {section ? (
        <>
          <TextField label={t("builder.section.summary")} multiline minRows={2} value={draft.summary} error={problems["summary"]} onChange={(event) => (forget("summary"), setDraft({ ...draft, summary: event.target.value }))} />
          <FormControlLabel control={<Switch checked={draft.shown} onChange={(event) => setDraft({ ...draft, shown: event.target.checked })} />} label={t("builder.section.shown")} />
          <Typography variant="h4" component="h3">
            {t("builder.module.access")}
          </Typography>
          <AccessFields address={`/activities/sections/${section.id}/conditions`} lead={t("builder.section.access.lead")} access={access} refer={refer} onChange={setAccess} />
        </>
      ) : null}
    </FormDialog>
  );
}
