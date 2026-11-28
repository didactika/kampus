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
 * type keeps (each with the field of its kind), the file of a material, and what makes it complete for a person.
 */

import Checkbox from "@mui/material/Checkbox";
import Dialog from "@mui/material/Dialog";
import DialogActions from "@mui/material/DialogActions";
import DialogContent from "@mui/material/DialogContent";
import DialogTitle from "@mui/material/DialogTitle";
import FormControlLabel from "@mui/material/FormControlLabel";
import FormGroup from "@mui/material/FormGroup";
import Stack from "@mui/material/Stack";
import Switch from "@mui/material/Switch";
import Tab from "@mui/material/Tab";
import Tabs from "@mui/material/Tabs";
import Typography from "@mui/material/Typography";
import { useEffect, useId, useState } from "react";

import { Button, TextField, useToast } from "@kampus/ui";

import { browserApi } from "../../../api/browser";
import { ApiError } from "../../../api/problem";
import type { CourseModule } from "../../../api/types";
import { useI18n } from "../../../i18n/I18nProvider";
import { SettingControl } from "../../admin/settings/SettingControl";
import { ConditionsEditor, type Referable } from "./ConditionsEditor";
import { type Listed, type Node, listOf, treeOf } from "./conditions";
import { UploadField } from "../../files/UploadField";
import { saveModule } from "./builder-api";
import { type ModuleType, typeName } from "./types";

/** What a course module may require of a person, in order. */
const RULES = ["manual", "view", "submit", "grade", "pass"] as const;

/** The rules that mean something for a material: it is only seen. */
const MATERIAL_RULES: readonly string[] = ["manual", "view"];

/** `<ModuleDialog module={module} type={type} onClose={close} onSaved={refresh} />` */
export function ModuleDialog({ module, type, refer, onClose, onSaved }: { readonly module: CourseModule | null; readonly type: ModuleType | undefined; readonly refer: Referable; readonly onClose: () => void; readonly onSaved: () => void }) {
  const { t } = useI18n();
  const toast = useToast();
  const id = useId();
  const [tab, setTab] = useState<"general" | "access" | "completion">("general");
  const [access, setAccess] = useState<{ readonly listed: Listed | null; readonly shown: boolean; readonly changed: boolean } | null>(null);
  const [draft, setDraft] = useState({ title: "", shown: true, listed: true, settings: {} as Record<string, unknown> });
  const [rules, setRules] = useState<readonly string[] | null>(null);
  const [file, setFile] = useState<{ readonly name: string } | null>(null);
  const [busy, setBusy] = useState(false);

  // Only another course module starts the draft again: a refresh of the page while it is open keeps what is typed.
  useEffect(() => {
    if (!module) return undefined;
    setTab("general");
    setDraft({ title: module.title, shown: module.visibility.mode !== "hidden", listed: module.on_course_page, settings: { ...(module.settings as Record<string, unknown>) } });
    let current = true;
    setRules(null);
    setAccess(null);
    browserApi<{ readonly show_when_unmet: boolean; readonly tree: Node }>(`/activities/course-modules/${module.id}/conditions`)
      .then((found) => current && setAccess({ listed: listOf(found.tree), shown: found.show_when_unmet, changed: false }))
      .catch(() => current && setAccess({ listed: { combine: "all", conditions: [] }, shown: true, changed: false }));
    browserApi<string[]>(`/progress/course-modules/${module.id}/rules`)
      .then((kinds) => current && setRules(kinds))
      .catch(() => current && setRules([]));
    setFile(null);
    if (type?.features.includes("files")) {
      browserApi<{ readonly file: string }>(`/activities/course-modules/${module.id}/file`)
        .then((attached) => browserApi<{ readonly name: string }>(`/files/files/${attached.file}`))
        .then((found) => current && setFile(found))
        .catch(() => undefined);
    }
    return () => {
      current = false;
    };
  }, [module?.id]);

  async function save() {
    if (!module) return;
    setBusy(true);
    try {
      await saveModule(module, draft);
      if (rules !== null) await browserApi(`/progress/course-modules/${module.id}/rules`, { method: "PUT", body: { kinds: rules } });
      if (access?.changed && access.listed) await browserApi(`/activities/course-modules/${module.id}/conditions`, { method: "PUT", body: { show_when_unmet: access.shown, tree: treeOf(access.listed) } });
      toast(t("builder.module.saved"), "success");
      onSaved();
    } catch (error) {
      toast(error instanceof ApiError && error.status === 412 ? t("profile.conflict") : t("builder.failed"), "danger");
    } finally {
      setBusy(false);
    }
  }

  const offered = type?.kind === "material" ? RULES.filter((r) => MATERIAL_RULES.includes(r)) : RULES;
  const label = (key: string) => {
    const text = t(`${module?.type}.${key}`);
    return text === `${module?.type}.${key}` ? key : text;
  };

  return (
    <Dialog open={module !== null} onClose={() => !busy && onClose()} fullWidth maxWidth="md">
      <DialogTitle>{module ? t("builder.module.edit", { name: module.title }) : ""}</DialogTitle>
      <Tabs value={tab} onChange={(_, next: "general" | "access" | "completion") => setTab(next)} sx={{ px: 3 }} aria-label={t("builder.module.tabs")}>
        <Tab value="general" label={t("builder.module.general")} />
        <Tab value="access" label={t("builder.module.access")} />
        <Tab value="completion" label={t("builder.module.completion")} />
      </Tabs>
      <DialogContent>
        {tab === "general" ? (
          <Stack spacing={2.5} sx={{ pt: 1 }}>
            <Typography variant="body2" color="text.secondary">
              {type ? typeName(t, type) : module?.type}
            </Typography>
            <TextField label={t("builder.module.title")} required width="long" value={draft.title} onChange={(event) => setDraft({ ...draft, title: event.target.value })} />
            <Stack direction={{ xs: "column", sm: "row" }} spacing={2}>
              <FormControlLabel control={<Switch checked={draft.shown} onChange={(event) => setDraft({ ...draft, shown: event.target.checked })} />} label={t("builder.module.shown")} />
              <FormControlLabel control={<Switch checked={draft.listed} onChange={(event) => setDraft({ ...draft, listed: event.target.checked })} />} label={t("builder.module.listed")} />
            </Stack>
            {(type?.settings ?? []).map((setting) => (
              <Stack key={setting.key} spacing={0.75}>
                <Typography variant="subtitle2" id={`${id}-${setting.key}`}>
                  {label(setting.key)}
                </Typography>
                <SettingControl
                  setting={{ key: `${module?.type}.${setting.key}`, kind: setting.kind, summary: label(setting.key) }}
                  value={draft.settings[setting.key] ?? ""}
                  onChange={(value) => setDraft({ ...draft, settings: { ...draft.settings, [setting.key]: value } })}
                  disabled={busy}
                  labelledBy={`${id}-${setting.key}`}
                  describedBy={`${id}-${setting.key}`}
                  invalid={false}
                  installed={{}}
                />
              </Stack>
            ))}
            {module && type?.features.includes("files") ? (
              <Stack spacing={1}>
                <Typography variant="subtitle2">{t("builder.module.file")}</Typography>
                <Typography variant="body2" color="text.secondary">
                  {file ? t("builder.module.file.now", { name: file.name }) : t("builder.module.file.none")}
                </Typography>
                <UploadField
                  area="activities.material"
                  scope={module.scope}
                  label={file ? t("builder.module.file.replace") : t("builder.module.file.add")}
                  onUploaded={(uploaded) => {
                    void browserApi(`/activities/course-modules/${module.id}/file`, { method: "PUT", body: { file: uploaded.id } }).then(
                      () => {
                        setFile({ name: uploaded.name });
                        toast(t("builder.module.file.saved"), "success");
                      },
                      () => toast(t("builder.failed"), "danger"),
                    );
                  }}
                />
              </Stack>
            ) : null}
          </Stack>
        ) : tab === "access" ? (
          <Stack spacing={1.5} sx={{ pt: 1 }}>
            <Typography variant="body2" color="text.secondary">
              {t("builder.module.access.lead")}
            </Typography>
            {access ? (
              <ConditionsEditor
                listed={access.listed}
                shown={access.shown}
                refer={{ ...refer, modules: refer.modules.filter((m) => m.id !== module?.id) }}
                onChange={(listed) => setAccess({ ...access, listed, changed: true })}
                onShown={(shown) => setAccess({ ...access, shown, changed: true })}
              />
            ) : null}
          </Stack>
        ) : (
          <Stack spacing={1.5} sx={{ pt: 1 }}>
            <Typography variant="body2" color="text.secondary">
              {t("builder.module.completion.lead")}
            </Typography>
            {rules === null ? null : (
              <FormGroup>
                {offered.map((rule) => (
                  <FormControlLabel
                    key={rule}
                    control={<Checkbox checked={rules.includes(rule)} onChange={(event) => setRules(event.target.checked ? [...rules, rule] : rules.filter((r) => r !== rule))} />}
                    label={t(`builder.rule.${rule}`)}
                  />
                ))}
              </FormGroup>
            )}
            {rules !== null && rules.length === 0 ? (
              <Typography variant="caption" color="text.secondary">
                {t("builder.module.completion.none")}
              </Typography>
            ) : null}
          </Stack>
        )}
      </DialogContent>
      <DialogActions>
        <Button variant="text" disabled={busy} onClick={onClose}>
          {t("changes.discard")}
        </Button>
        <Button variant="filled" icon="check" busy={busy} disabled={!draft.title.trim()} onClick={() => void save()}>
          {t("builder.module.save")}
        </Button>
      </DialogActions>
    </Dialog>
  );
}
