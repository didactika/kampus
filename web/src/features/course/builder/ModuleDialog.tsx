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

/** A course module edited in a dialog over the course: what it is, who may open it and what completes it, each in its part. */

import Stack from "@mui/material/Stack";
import Tab from "@mui/material/Tab";
import Tabs from "@mui/material/Tabs";
import Typography from "@mui/material/Typography";
import { useEffect, useId, useState } from "react";

import type { CourseModule } from "../../../api/types";
import { useI18n } from "../../../i18n/I18nProvider";
import { FormDialog } from "../../shell/FormDialog";
import type { Referable } from "./ConditionsEditor";
import { CompletionFields, GeneralFields, ModuleAccessFields } from "./ModuleFields";
import { type ModuleType, typeName } from "./types";
import { useModuleForm } from "./useModuleForm";

/** The tabs of the dialog. */
const TABS = ["general", "access", "completion"] as const;

/** A tab of the dialog. */
export type ModuleTab = (typeof TABS)[number];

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
  const { t } = useI18n();
  const id = useId();
  const form = useModuleForm(module, type, onSaved);
  const [tab, setTab] = useState<ModuleTab>(start);
  useEffect(() => {
    if (module) setTab(start);
  }, [module?.id]);

  return (
    <FormDialog open={module !== null} title={module ? t("builder.module.edit", { name: module.title }) : ""} submit={t("builder.module.save")} busy={form.busy} ready={form.ready} maxWidth="md" onSubmit={form.save} onClose={onClose}>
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
            <GeneralFields form={form} />
          </>
        ) : tab === "access" ? <ModuleAccessFields form={form} refer={refer} /> : <CompletionFields form={form} />}
      </Stack>
    </FormDialog>
  );
}
