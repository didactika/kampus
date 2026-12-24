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

/** The settings of an activity on a page of its own: what it is, who may open it and what completes it, saved together from the floating bar. */

import Stack from "@mui/material/Stack";
import { useRouter } from "next/navigation";

import { ChangesBar, SectionCard } from "@kampus/ui";

import type { CourseModule } from "../../../api/types";
import { useI18n } from "../../../i18n/I18nProvider";
import { useLeaveGuard } from "../../shell/LeaveGuard";
import type { Referable } from "../builder/ConditionsEditor";
import { CompletionFields, GeneralFields, ModuleAccessFields } from "../builder/ModuleFields";
import type { ModuleType } from "../builder/types";
import { useModuleForm } from "../builder/useModuleForm";

/** The props of `ActivitySettings`. */
export interface ActivitySettingsProps {
  readonly module: CourseModule;
  readonly type: ModuleType | undefined;
  readonly refer: Referable;
}

/** `<ActivitySettings module={module} type={type} refer={refer} />` */
export function ActivitySettings({ module, type, refer }: ActivitySettingsProps) {
  const { t } = useI18n();
  const router = useRouter();
  const form = useModuleForm(module, type, () => router.refresh());
  const guard = useLeaveGuard(form.dirty);
  return (
    <Stack spacing={3}>
      <SectionCard icon="settings" title={t("builder.module.general")}>
        <Stack spacing={2.5}>
          <GeneralFields form={form} />
        </Stack>
      </SectionCard>
      <SectionCard icon="lock" title={t("builder.module.access")}>
        <Stack spacing={1.5}>
          <ModuleAccessFields form={form} refer={refer} />
        </Stack>
      </SectionCard>
      <SectionCard icon="task_alt" title={t("builder.module.completion")}>
        <Stack spacing={1.5}>
          <CompletionFields form={form} />
        </Stack>
      </SectionCard>
      <ChangesBar open={form.dirty} label={module.title} message={t("changes.unsaved")} saveLabel={t("builder.module.save")} discardLabel={t("changes.discard")} busy={form.busy} onSave={form.save} onDiscard={form.discard} />
      {guard}
    </Stack>
  );
}
