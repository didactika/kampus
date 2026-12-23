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
 * The settings a category or a course sets for itself and what is below it, by module: those that mean something at
 * that level, each with its field and its inherited value; changes wait in the floating bar until they are saved.
 */

import Stack from "@mui/material/Stack";
import Typography from "@mui/material/Typography";
import { useMemo, useState } from "react";

import { ChangesBar, SectionCard } from "@kampus/ui";

import type { ScopeSetting } from "../../../api/types";
import { useI18n } from "../../../i18n/I18nProvider";
import { componentName } from "../../../i18n/names";
import { HistoryDialog } from "./HistoryDialog";
import { SettingItem } from "./SettingItem";
import { useSettingDrafts } from "./useSettingDrafts";

/** `<ScopeSettings scope={course} name="Physics" settings={settings} installed={installed} />` */
export function ScopeSettings({ scope, name, settings, installed }: { readonly scope: string; readonly name: string; readonly settings: readonly ScopeSetting[]; readonly installed: Readonly<Record<string, readonly string[]>> }) {
  const { t } = useI18n();
  const [history, setHistory] = useState<ScopeSetting | null>(null);
  const { drafts, failed, busy, change, save, reset, discard, guard } = useSettingDrafts(settings, scope);
  const modules = useMemo(() => {
    const byModule = new Map<string, ScopeSetting[]>();
    for (const setting of settings) byModule.set(setting.module, [...(byModule.get(setting.module) ?? []), setting]);
    return [...byModule.entries()].sort(([a], [b]) => componentName(t, a).localeCompare(componentName(t, b)));
  }, [settings, t]);

  return (
    <Stack spacing={2.5}>
      {modules.length ? (
        modules.map(([module, items]) => (
          <SectionCard key={module} title={componentName(t, module)}>
            {items.map((setting) => (
              <SettingItem
                key={setting.key}
                setting={setting}
                scope={scope}
                draft={drafts.get(setting.key)}
                failed={failed.get(setting.key)}
                busy={busy}
                onChange={(draft) => change(setting, draft)}
                onReset={() => void reset(setting)}
                onHistory={() => setHistory(setting)}
                installed={installed}
              />
            ))}
          </SectionCard>
        ))
      ) : (
        <Typography color="text.secondary">{t("admin.scope.settings.none")}</Typography>
      )}
      <ChangesBar open={drafts.size > 0} label={name} message={t("admin.changes", { n: drafts.size })} saveLabel={t("admin.save")} discardLabel={t("changes.discard")} busy={busy} onSave={() => void save()} onDiscard={discard} />
      <HistoryDialog scope={scope} setting={history} onClose={() => setHistory(null)} />
      {guard}
    </Stack>
  );
}
