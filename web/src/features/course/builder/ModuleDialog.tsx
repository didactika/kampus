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
import { useEffect, useId, useMemo, useState } from "react";

import { Loading, TextField } from "@kampus/ui";

import { browserApi } from "../../../api/browser";
import { isAbsent } from "../../../api/problem";
import type { CourseModule } from "../../../api/types";
import { useI18n } from "../../../i18n/I18nProvider";
import { settingHint, settingName } from "../../../i18n/names";
import { SettingControl } from "../../admin/settings/SettingControl";
import { UploadField } from "../../files/UploadField";
import { Failure } from "../../shell/Failure";
import { FormDialog } from "../../shell/FormDialog";
import { useAction } from "../../shell/useAction";
import { useRead, type Read } from "../../shell/useRead";
import { saveModule } from "./builder-api";
import { ConditionsEditor, type Referable } from "./ConditionsEditor";
import { type Access, accessOf, type Conditions, treeOf } from "./conditions";
import { typeName, type ModuleType } from "./types";

/** What a course module may require of a person, in order. */
const RULES = ["manual", "view", "submit", "grade", "pass"] as const;

/** The rules that mean something for a material: it is only seen. */
const MATERIAL_RULES: readonly string[] = ["manual", "view"];

/** The tabs of the dialog. */
const TABS = ["general", "access", "completion"] as const;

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

/** What a tab shows until what it changes is read, or when it could not be. */
function Unread({ read }: { readonly read: Read<unknown> }) {
  const { t } = useI18n();
  return read.failure ? <Failure error={read.failure as Error} onRetry={read.again} /> : <Loading label={t("loading")} />;
}

/** The props of `ModuleDialog`. */
export interface ModuleDialogProps {
  /** The course module; closed without one. */
  readonly module: CourseModule | null;
  readonly type: ModuleType | undefined;
  readonly refer: Referable;
  readonly onClose: () => void;
  readonly onSaved: () => void;
}

/** `<ModuleDialog module={module} type={type} refer={…} onClose={close} onSaved={refresh} />` */
export function ModuleDialog({ module, type, refer, onClose, onSaved }: ModuleDialogProps) {
  const { t } = useI18n();
  const { busy, run, problems, forget } = useAction({ otherwise: t("builder.failed") });
  const id = useId();
  const [tab, setTab] = useState<(typeof TABS)[number]>("general");
  const [draft, setDraft] = useState({ title: "", shown: true, listed: true, settings: {} as Readonly<Record<string, unknown>> });
  const [version, setVersion] = useState(0);
  /** What the person changed of the access and of the rules; nothing while they are as the course has them. */
  const [access, setAccess] = useState<Access | null>(null);
  const [rules, setRules] = useState<readonly string[] | null>(null);

  const own = module ? `/activities/course-modules/${module.id}` : null;
  const material = Boolean(type?.features.includes("files"));
  const conditions = useRead<Conditions | null>(own && `${own}/conditions`);
  const required = useRead<readonly string[]>(module && `/progress/course-modules/${module.id}/rules`);
  const file = useRead(own && material ? `${own}/file` : null, fileOf);
  const kept = useMemo(() => (conditions.data === undefined ? null : accessOf(conditions.data)), [conditions.data]);

  // Only another course module starts the draft again: a refresh of the page while it is open keeps what is typed.
  useEffect(() => {
    if (!module) return;
    setTab("general");
    setDraft({ title: module.title, shown: module.visibility.mode !== "hidden", listed: module.on_course_page, settings: { ...(module.settings as Record<string, unknown>) } });
    setVersion(module.version);
    setAccess(null);
    setRules(null);
    forget();
  }, [module?.id]);

  const save = () =>
    module &&
    run(
      async () => {
        // What is saved first has a new version, for another try when what follows fails.
        setVersion((await saveModule({ ...module, version }, draft)).version);
        if (rules) await browserApi(`/progress/course-modules/${module.id}/rules`, { method: "PUT", body: { kinds: rules } });
        if (access?.listed) await browserApi(`${own}/conditions`, { method: "PUT", body: { show_when_unmet: access.shown, tree: treeOf(access.listed) } });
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

  const shownAccess = access ?? kept;
  const shownRules = rules ?? required.data ?? null;
  const offered = type?.kind === "material" ? RULES.filter((r) => MATERIAL_RULES.includes(r)) : RULES;
  const label = (key: string) => settingName(t, `${module?.type}.${key}`, key);
  const hint = (key: string) => settingHint(t, `${module?.type}.${key}`);

  return (
    <FormDialog open={module !== null} title={module ? t("builder.module.edit", { name: module.title }) : ""} submit={t("builder.module.save")} busy={busy} ready={Boolean(draft.title.trim())} maxWidth="md" onSubmit={() => void save()} onClose={onClose}>
      <Tabs value={tab} onChange={(_, next: (typeof TABS)[number]) => setTab(next)} aria-label={t("builder.module.tabs")} sx={{ position: "sticky", top: 0, zIndex: 1, bgcolor: "background.paper" }}>
        {TABS.map((value) => (
          <Tab key={value} value={value} id={`${id}-${value}`} aria-controls={`${id}-panel`} label={t(`builder.module.${value}`)} />
        ))}
      </Tabs>
      <Stack role="tabpanel" id={`${id}-panel`} aria-labelledby={`${id}-${tab}`} spacing={tab === "general" ? 2.5 : 1.5}>
        {tab === "general" ? (
          <>
            <Typography variant="body2" color="text.secondary">
              {type ? typeName(t, type) : module?.type}
            </Typography>
            <TextField label={t("builder.module.title")} required width="long" value={draft.title} error={problems["title"]} onChange={(event) => (forget("title"), setDraft({ ...draft, title: event.target.value }))} />
            <Stack direction={{ xs: "column", sm: "row" }} spacing={2}>
              <FormControlLabel control={<Switch checked={draft.shown} onChange={(event) => setDraft({ ...draft, shown: event.target.checked })} />} label={t("builder.module.shown")} />
              <FormControlLabel control={<Switch checked={draft.listed} onChange={(event) => setDraft({ ...draft, listed: event.target.checked })} />} label={t("builder.module.listed")} />
            </Stack>
            {(type?.settings ?? []).map((setting) => (
              <Stack key={setting.key} spacing={0.75}>
                <Typography variant="subtitle2" id={`${id}-${setting.key}`}>
                  {label(setting.key)}
                </Typography>
                {hint(setting.key) ? (
                  <Typography variant="body2" color="text.secondary" id={`${id}-${setting.key}-hint`}>
                    {hint(setting.key)}
                  </Typography>
                ) : null}
                <SettingControl
                  setting={{ key: `${module?.type}.${setting.key}`, kind: setting.kind, summary: label(setting.key) }}
                  value={draft.settings[setting.key] ?? ""}
                  onChange={(value) => setDraft({ ...draft, settings: { ...draft.settings, [setting.key]: value } })}
                  disabled={busy}
                  labelledBy={`${id}-${setting.key}`}
                  describedBy={hint(setting.key) ? `${id}-${setting.key}-hint` : `${id}-${setting.key}`}
                  invalid={false}
                  installed={{}}
                  lines
                />
              </Stack>
            ))}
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
          <>
            <Typography variant="body2" color="text.secondary">
              {t("builder.module.access.lead")}
            </Typography>
            {shownAccess ? (
              <ConditionsEditor
                listed={shownAccess.listed}
                shown={shownAccess.shown}
                refer={{ ...refer, modules: refer.modules.filter((m) => m.id !== module?.id) }}
                onChange={(listed) => setAccess({ ...shownAccess, listed })}
                onShown={(shown) => setAccess({ ...shownAccess, shown })}
              />
            ) : (
              <Unread read={conditions} />
            )}
          </>
        ) : (
          <>
            <Typography variant="body2" color="text.secondary">
              {t("builder.module.completion.lead")}
            </Typography>
            {shownRules ? (
              <FormGroup>
                {offered.map((rule) => (
                  <FormControlLabel
                    key={rule}
                    control={<Checkbox checked={shownRules.includes(rule)} onChange={(event) => setRules(event.target.checked ? [...shownRules, rule] : shownRules.filter((r) => r !== rule))} />}
                    label={t(`builder.rule.${rule}`)}
                  />
                ))}
              </FormGroup>
            ) : (
              <Unread read={required} />
            )}
            {shownRules?.length === 0 ? (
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
