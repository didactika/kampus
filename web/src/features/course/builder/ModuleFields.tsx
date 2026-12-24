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

/** The fields of a course module in three parts, for the dialog and the page that hold them: what it is, who may open it and what completes it. */

import Checkbox from "@mui/material/Checkbox";
import FormControlLabel from "@mui/material/FormControlLabel";
import FormGroup from "@mui/material/FormGroup";
import Stack from "@mui/material/Stack";
import Switch from "@mui/material/Switch";
import Typography from "@mui/material/Typography";
import { useId } from "react";

import { TextField } from "@kampus/ui";

import { browserApi } from "../../../api/browser";
import { isAbsent } from "../../../api/problem";
import { useI18n } from "../../../i18n/I18nProvider";
import { settingHint, settingName } from "../../../i18n/names";
import { SettingControl } from "../../admin/settings/SettingControl";
import { UploadField } from "../../files/UploadField";
import { useRead } from "../../shell/useRead";
import { AccessFields, Unread } from "./AccessFields";
import type { Referable } from "./ConditionsEditor";
import { typeName } from "./types";
import type { ModuleForm } from "./useModuleForm";

/** What a course module may require of a person, in order. */
const RULES = ["manual", "view", "submit", "grade", "pass"] as const;

/** The rules that mean something for a material: it is only seen. */
const MATERIAL_RULES: readonly string[] = ["manual", "view"];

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

/** The file of a material and the way to replace it, which is kept as soon as it is sent. */
function MaterialFile({ form }: { readonly form: ModuleForm }) {
  const { t } = useI18n();
  const module = form.module!;
  const address = `/activities/course-modules/${module.id}/file`;
  const file = useRead(address, fileOf);
  const attach = (uploaded: { readonly id: string }) =>
    void form.run(
      async () => {
        await browserApi(address, { method: "PUT", body: { file: uploaded.id } });
        file.again();
      },
      { done: t("builder.module.file.saved") },
    );
  return (
    <Stack spacing={1}>
      <Typography variant="subtitle2">{t("builder.module.file")}</Typography>
      <Typography variant="body2" color="text.secondary">
        {file.data ? t("builder.module.file.now", { name: file.data.name }) : t("builder.module.file.none")}
      </Typography>
      <UploadField area="activities.material" scope={module.scope} label={file.data ? t("builder.module.file.replace") : t("builder.module.file.add")} onUploaded={attach} />
    </Stack>
  );
}

/** The title, whether it is shown and listed, the settings its type keeps and the file of a material. */
export function GeneralFields({ form }: { readonly form: ModuleForm }) {
  const { t } = useI18n();
  const id = useId();
  const { module, type, draft, change } = form;
  const label = (key: string) => settingName(t, `${module?.type}.${key}`, key);
  const hint = (key: string) => settingHint(t, `${module?.type}.${key}`);
  return (
    <>
      <Typography variant="body2" color="text.secondary">
        {typeName(t, type)}
      </Typography>
      <TextField label={t("builder.module.title")} required width="long" value={draft.title} error={form.problems["title"]} onChange={(event) => change({ title: event.target.value })} />
      <Stack direction={{ xs: "column", sm: "row" }} spacing={2}>
        <FormControlLabel control={<Switch checked={draft.shown} onChange={(event) => change({ shown: event.target.checked })} />} label={t("builder.module.shown")} />
        <FormControlLabel control={<Switch checked={draft.listed} onChange={(event) => change({ listed: event.target.checked })} />} label={t("builder.module.listed")} />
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
            onChange={(value) => change({ settings: { ...draft.settings, [setting.key]: value } })}
            disabled={form.busy}
            labelledBy={`${id}-${setting.key}`}
            describedBy={hint(setting.key) ? `${id}-${setting.key}-hint` : `${id}-${setting.key}`}
            invalid={false}
            installed={{}}
            lines
          />
        </Stack>
      ))}
      {module && type?.features.includes("files") ? <MaterialFile form={form} /> : null}
    </>
  );
}

/** Who may open it, and whether whoever may not is told of it. */
export function ModuleAccessFields({ form, refer }: { readonly form: ModuleForm; readonly refer: Referable }) {
  const { t } = useI18n();
  const id = form.module?.id;
  return (
    <AccessFields
      key={form.round}
      address={id ? `/activities/course-modules/${id}/conditions` : null}
      lead={t("builder.module.access.lead")}
      access={form.access}
      refer={{ ...refer, modules: refer.modules.filter((m) => m.id !== id) }}
      onChange={form.setAccess}
    />
  );
}

/** What makes it complete for a person. */
export function CompletionFields({ form }: { readonly form: ModuleForm }) {
  const { t } = useI18n();
  const shown = form.rules ?? form.required.data ?? null;
  const offered = form.type?.kind === "material" ? RULES.filter((r) => MATERIAL_RULES.includes(r)) : RULES;
  return (
    <>
      <Typography variant="body2" color="text.secondary">
        {t("builder.module.completion.lead")}
      </Typography>
      {shown ? (
        <FormGroup>
          {offered.map((rule) => (
            <FormControlLabel
              key={rule}
              control={<Checkbox checked={shown.includes(rule)} onChange={(event) => form.setRules(event.target.checked ? [...shown, rule] : shown.filter((r) => r !== rule))} />}
              label={t(`builder.rule.${rule}`)}
            />
          ))}
        </FormGroup>
      ) : (
        <Unread read={form.required} />
      )}
      {shown?.length === 0 ? (
        <Typography variant="caption" color="text.secondary">
          {t("builder.module.completion.none")}
        </Typography>
      ) : null}
    </>
  );
}
