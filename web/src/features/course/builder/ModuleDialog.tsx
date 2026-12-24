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
 * A course module edited in a dialog: its title, whether it is shown and listed on the course page, the settings its
 * type keeps (each with the field of its kind), the file of a material, and what makes it complete for a person. Only
 * what the person changed is saved, and what could not be read is never written over.
 */

import Checkbox from "@mui/material/Checkbox";
import FormControlLabel from "@mui/material/FormControlLabel";
import FormGroup from "@mui/material/FormGroup";
import Stack from "@mui/material/Stack";
import Switch from "@mui/material/Switch";
import Tab from "@mui/material/Tab";
import Tabs from "@mui/material/Tabs";
import Typography from "@mui/material/Typography";
import { useEffect, useId, useState } from "react";

import { TextField } from "@kampus/ui";

import { browserApi } from "../../../api/browser";
import { isAbsent } from "../../../api/problem";
import type { CourseModule } from "../../../api/types";
import { useI18n } from "../../../i18n/I18nProvider";
import { UploadField } from "../../files/UploadField";
import { FormDialog } from "../../shell/FormDialog";
import { useAction } from "../../shell/useAction";
import { useRead } from "../../shell/useRead";
import { AccessFields, Unread } from "./AccessFields";
import { saveModule } from "./builder-api";
import type { Referable } from "./ConditionsEditor";
import { type Access, conditionsOf } from "./conditions";
import { rulesOf } from "./type-settings";
import { TypeSettings } from "./TypeSettings";
import { typeName, type ModuleType } from "./types";

/** The tabs of the dialog. */
const TABS = ["general", "access", "completion"] as const;

/** A tab of the dialog. */
export type ModuleTab = (typeof TABS)[number];

/** The rules a type adds to those of every course module: those this one requires, and all it offers. */
interface TypeRules {
  readonly required: readonly string[];
  readonly offered: readonly { readonly code: string; readonly summary: string }[];
}

/** The key of the text of a rule of a type: `activity_poll.answered` is `activity_poll.rule.answered`. */
const ruleText = (code: string) => code.replace(".", ".rule.");

/** The file of a material, or null when it has none. */
async function fileOf(address: string): Promise<{ readonly name: string } | null> {
  try {
    const attached = await browserApi<{ readonly file: string }>(address);
    return await browserApi<{ readonly name: string }>(`/files/files/${attached.file}`);
  } catch (failure) {
    if (isAbsent(failure)) return null;
    throw failure;
  }
}

/** The props of `ModuleDialog`. */
export interface ModuleDialogProps {
  /** The course module; closed without one. */
  readonly module: CourseModule | null;
  readonly type: ModuleType | undefined;
  readonly refer: Referable;
  /** The tab it opens in; the general one unless told. */
  readonly start?: ModuleTab;
  readonly onClose: () => void;
  readonly onSaved: () => void;
}

/** `<ModuleDialog module={module} type={type} refer={…} onClose={close} onSaved={refresh} />` */
export function ModuleDialog({ module, type, refer, start = "general", onClose, onSaved }: ModuleDialogProps) {
  const { t, or } = useI18n();
  const { busy, run, problems, forget } = useAction({ otherwise: t("builder.failed") });
  const id = useId();
  const [tab, setTab] = useState<ModuleTab>(start);
  const [draft, setDraft] = useState({ title: "", shown: true, listed: true, settings: {} as Readonly<Record<string, unknown>> });
  const [version, setVersion] = useState(0);
  /** What the person changed of the access and of the rules; nothing while they are as the course has them. */
  const [access, setAccess] = useState<Access | null>(null);
  const [rules, setRules] = useState<readonly string[] | null>(null);
  const [ownRules, setOwnRules] = useState<readonly string[] | null>(null);

  const own = module ? `/activities/course-modules/${module.id}` : null;
  const material = Boolean(type?.features.includes("files"));
  const required = useRead<readonly string[]>(module && `/progress/course-modules/${module.id}/rules`);
  const typed = useRead<TypeRules>(module && `/progress/course-modules/${module.id}/type-rules`);
  const file = useRead(own && material ? `${own}/file` : null, fileOf);

  // Only another course module starts the draft again: a refresh of the page while it is open keeps what is typed.
  useEffect(() => {
    if (!module) return;
    setTab(start);
    setDraft({ title: module.title, shown: module.visibility.mode !== "hidden", listed: module.on_course_page, settings: { ...(module.settings as Record<string, unknown>) } });
    setVersion(module.version);
    setAccess(null);
    setRules(null);
    setOwnRules(null);
    forget();
  }, [module?.id]);

  const save = () =>
    module &&
    run(
      async () => {
        // What is saved first has a new version, for another try when what follows fails.
        setVersion((await saveModule({ ...module, version }, draft)).version);
        if (rules) await browserApi(`/progress/course-modules/${module.id}/rules`, { method: "PUT", body: { kinds: rules } });
        if (ownRules) await browserApi(`/progress/course-modules/${module.id}/type-rules`, { method: "PUT", body: { rules: ownRules } });
        const conditions = conditionsOf(access);
        if (conditions !== undefined) await browserApi(`${own}/conditions`, { method: "PUT", body: conditions });
        onSaved();
      },
      { done: t("builder.module.saved") },
    );

  const attach = (uploaded: { readonly id: string }) =>
    void run(
      async () => {
        await browserApi(`${own}/file`, { method: "PUT", body: { file: uploaded.id } });
        file.again();
      },
      { done: t("builder.module.file.saved") },
    );

  const shownRules = rules ?? required.data ?? null;
  const ownRequired = ownRules ?? typed.data?.required ?? [];

  return (
    <FormDialog open={module !== null} title={module ? t("builder.module.edit", { name: module.title }) : ""} submit={t("builder.module.save")} busy={busy} ready={Boolean(draft.title.trim())} maxWidth="md" onSubmit={() => void save()} onClose={onClose}>
      <Tabs value={tab} onChange={(_, next: ModuleTab) => setTab(next)} aria-label={t("builder.module.tabs")} sx={{ position: "sticky", top: 0, zIndex: 1 }}>
        {TABS.map((value) => (
          <Tab key={value} value={value} id={`${id}-${value}`} aria-controls={`${id}-panel`} label={t(`builder.module.${value}`)} />
        ))}
      </Tabs>
      <Stack role="tabpanel" id={`${id}-panel`} aria-labelledby={`${id}-${tab}`} spacing={tab === "general" ? 2.5 : 1.5}>
        {tab === "general" ? (
          <>
            <Typography variant="body2" color="text.secondary">
              {typeName(t, type)}
            </Typography>
            <TextField label={t("builder.module.title")} required width="long" value={draft.title} error={problems["title"]} onChange={(event) => (forget("title"), setDraft({ ...draft, title: event.target.value }))} />
            <Stack direction={{ xs: "column", sm: "row" }} spacing={2}>
              <FormControlLabel control={<Switch checked={draft.shown} onChange={(event) => setDraft({ ...draft, shown: event.target.checked })} />} label={t("builder.module.shown")} />
              <FormControlLabel control={<Switch checked={draft.listed} onChange={(event) => setDraft({ ...draft, listed: event.target.checked })} />} label={t("builder.module.listed")} />
            </Stack>
            {module && type ? <TypeSettings type={type} scope={module.scope} values={draft.settings} disabled={busy} onChange={(settings) => setDraft({ ...draft, settings })} /> : null}
            {module && material ? (
              <Stack spacing={1}>
                <Typography variant="subtitle2">{t("builder.module.file")}</Typography>
                <Typography variant="body2" color="text.secondary">
                  {file.data ? t("builder.module.file.now", { name: file.data.name }) : t("builder.module.file.none")}
                </Typography>
                <UploadField area="activities.material" scope={module.scope} label={file.data ? t("builder.module.file.replace") : t("builder.module.file.add")} onUploaded={attach} />
              </Stack>
            ) : null}
          </>
        ) : tab === "access" ? (
          <AccessFields address={own && `${own}/conditions`} lead={t("builder.module.access.lead")} access={access} refer={{ ...refer, modules: refer.modules.filter((m) => m.id !== module?.id) }} onChange={setAccess} />
        ) : (
          <>
            <Typography variant="body2" color="text.secondary">
              {t("builder.module.completion.lead")}
            </Typography>
            {shownRules ? (
              <FormGroup>
                {rulesOf(type).map((rule) => (
                  <FormControlLabel
                    key={rule}
                    control={<Checkbox checked={shownRules.includes(rule)} onChange={(event) => setRules(event.target.checked ? [...shownRules, rule] : shownRules.filter((r) => r !== rule))} />}
                    label={t(`builder.rule.${rule}`)}
                  />
                ))}
                {(typed.data?.offered ?? []).map((rule) => (
                  <FormControlLabel
                    key={rule.code}
                    control={<Checkbox checked={ownRequired.includes(rule.code)} onChange={(event) => setOwnRules(event.target.checked ? [...ownRequired, rule.code] : ownRequired.filter((r) => r !== rule.code))} />}
                    label={or(ruleText(rule.code), rule.summary)}
                  />
                ))}
              </FormGroup>
            ) : (
              <Unread read={required} />
            )}
            {shownRules?.length === 0 && ownRequired.length === 0 ? (
              <Typography variant="caption" color="text.secondary">
                {t("builder.module.completion.none")}
              </Typography>
            ) : null}
          </>
        )}
      </Stack>
    </FormDialog>
  );
}
