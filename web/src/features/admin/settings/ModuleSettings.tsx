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
 * The settings of one module at one level (the campus, or the platform for those set there), in the sections of their
 * groups. Changes wait in the floating bar until they are saved, each on the version it was read on, and leaving the
 * page with changes asks first.
 */

import Stack from "@mui/material/Stack";
import Typography from "@mui/material/Typography";
import { useMemo, useState } from "react";

import { ChangesBar, IconTile, SectionCard } from "@kampus/ui";

import type { ScopeSetting } from "../../../api/types";
import { useI18n } from "../../../i18n/I18nProvider";
import { PageHeader } from "../../shell/PageHeader";
import { MODULE_ICONS, ownPageOf } from "../sections";
import { LevelChoice } from "./LevelChoice";
import { same } from "./format";
import { HistoryDialog } from "./HistoryDialog";
import { SettingItem } from "./SettingItem";
import { useSettingDrafts } from "./useSettingDrafts";

/** A level the settings of a page may be set at. */
export interface Level {
  readonly kind: "campus" | "platform";
  readonly scope: string;
}

/** The props of `ModuleSettings`. */
export interface ModuleSettingsProps {
  readonly module: string;
  /** The level shown. */
  readonly level: Level;
  /** The levels the person may set the settings of this module at. */
  readonly levels: readonly Level["kind"][];
  readonly settings: readonly ScopeSetting[];
  /** The codes of the installed plugins of each type. */
  readonly installed: Readonly<Record<string, readonly string[]>>;
  /** Only the settings of this group, under a head of their own, such as an access method. */
  readonly only?: { readonly group: string; readonly title: string; readonly lead: string; readonly back: { readonly href: string; readonly label: string } };
}

/** `<ModuleSettings module="identity" level={campus} levels={["campus", "platform"]} settings={settings} />` */
export function ModuleSettings({ module, level, levels, settings: all, installed, only }: ModuleSettingsProps) {
  const { t } = useI18n();
  const [history, setHistory] = useState<ScopeSetting | null>(null);
  const settings = useMemo(() => all.filter((s) => (only ? s.group === only.group : ownPageOf(s.group) === null)), [all, only]);
  const { drafts, failed, busy, change, save, reset, discard, guard } = useSettingDrafts(settings, level.scope);
  const groups = useMemo(() => {
    const byGroup = new Map<string, ScopeSetting[]>();
    for (const setting of settings) byGroup.set(setting.group, [...(byGroup.get(setting.group) ?? []), setting]);
    return [...byGroup.entries()];
  }, [settings]);
  const changedCount = settings.filter((s) => !same(s.value, s.default_value)).length;

  return (
    <Stack spacing={3}>
      <PageHeader
        title={only ? only.title : t(`admin.module.${module}`)}
        lead={only ? only.lead : t(`admin.module.${module}.lead`) === `admin.module.${module}.lead` ? null : t(`admin.module.${module}.lead`)}
        back={only?.back}
        leading={<IconTile name={MODULE_ICONS[module] ?? "tune"} size="large" />}
        actions={<LevelChoice level={level.kind} levels={levels} />}
      />
      <Stack direction="row" sx={{ alignItems: "center", justifyContent: "space-between", flexWrap: "wrap", gap: 1, mt: -1 }}>
        <Typography variant="body2" color="text.secondary">
          {level.kind === "platform" ? t("admin.level.platform.lead") : changedCount ? t("admin.count.changed", { n: changedCount }) : t("admin.count.none")}
        </Typography>
      </Stack>
      {groups.map(([group, items]) => (
          <SectionCard key={group} title={t(`${module}.group.${group}`) === `${module}.group.${group}` ? t("admin.group.general") : t(`${module}.group.${group}`)}>
            {items.map((setting) => (
              <SettingItem
                key={setting.key}
                setting={setting}
                scope={level.scope}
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
        ))}
      <ChangesBar
        open={drafts.size > 0}
        label={t(`admin.module.${module}`)}
        message={t("admin.changes", { n: drafts.size })}
        saveLabel={t("admin.save")}
        discardLabel={t("changes.discard")}
        busy={busy}
        onSave={() => void save()}
        onDiscard={discard}
      />
      <HistoryDialog scope={level.scope} setting={history} onClose={() => setHistory(null)} />
      {guard}
    </Stack>
  );
}
