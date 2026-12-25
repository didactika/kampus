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
 * The languages of the site: every language the client has texts for, with how much of it is translated, installed or
 * not; only the installed ones are offered to choose and to write in. English is the base every other falls back to,
 * so it stays installed. The default language of the campus is spoken to whoever has chosen none of them, and its time
 * zone tells the dates to whoever has chosen none.
 */

import Stack from "@mui/material/Stack";
import Switch from "@mui/material/Switch";
import Tooltip from "@mui/material/Tooltip";
import { useMemo, useState } from "react";

import { RowList, Row, SectionCard, SelectField, StatusBadge } from "@kampus/ui";

import { browserApi, versioned } from "../../../api/browser";
import type { ScopeSetting } from "../../../api/types";
import { useI18n } from "../../../i18n/I18nProvider";
import { zoneChoices } from "../../../i18n/moments";
import { languageNameOf } from "../../../i18n/translator";
import { PageHeader } from "../../shell/PageHeader";
import { useAction } from "../../shell/useAction";
import { LevelChoice } from "../settings/LevelChoice";
import type { Level } from "../settings/ModuleSettings";

/** The language every other falls back to. */
const BASE = "en";

/** The props of `LanguagesEditor`. */
export interface LanguagesEditorProps {
  /** The level shown, and the levels the person may set the languages at. */
  readonly level: Level;
  readonly levels: readonly Level["kind"][];
  /** The setting of the languages installed at the level; null when the person may not install them there. */
  readonly installed: ScopeSetting | null;
  /** Every language the client has texts for, with how much of it is translated, from 0 to 1. */
  readonly available: readonly { readonly code: string; readonly complete: number }[];
  /** The languages installed at the level, as they are spoken. */
  readonly spoken: readonly string[];
  /** The setting of the default language at the level; null when the person may not choose it there. */
  readonly fallback: ScopeSetting | null;
  /** The default language at the level. */
  readonly current: string;
  /** The setting of the time zone at the level; null when the person may not choose it there. */
  readonly zone: ScopeSetting | null;
}

/** `<LanguagesEditor level={level} levels={["campus"]} available={[{ code: "en", complete: 1 }]} installed={setting} spoken={["en", "es"]} fallback={setting} current="es" zone={setting} />` */
export function LanguagesEditor({ level, levels, available, installed, spoken, fallback, current, zone }: LanguagesEditorProps) {
  const { t, language, number, languageName } = useI18n();
  const { run } = useAction({ refresh: true });
  const [busy, setBusy] = useState<string | null>(null);
  const at = typeof zone?.value === "string" ? zone.value : "UTC";
  const zones = useMemo(() => zoneChoices(at), [at]);

  const put = (setting: ScopeSetting, value: string, done: string) =>
    run(() => browserApi(`/settings/scopes/${level.scope}/${encodeURIComponent(setting.key)}`, { method: "PUT", headers: versioned(setting.version), body: { value, locked: setting.locked } }), { done });

  async function toggle(code: string, on: boolean) {
    if (!installed) return;
    setBusy(code);
    const next = available.map((one) => one.code).filter((l) => l === BASE || (l === code ? on : spoken.includes(l)));
    await put(installed, next.join(","), t(on ? "admin.languages.installed.done" : "admin.languages.removed.done", { language: languageNameOf(code) }));
    setBusy(null);
  }

  async function choose(code: string) {
    if (!fallback) return;
    setBusy("default");
    await put(fallback, code, t("admin.languages.default.done", { language: languageNameOf(code) }));
    setBusy(null);
  }

  async function place(chosen: string) {
    if (!zone) return;
    setBusy("zone");
    await put(zone, chosen, t("admin.languages.zone.done", { zone: chosen.replaceAll("_", " ") }));
    setBusy(null);
  }

  return (
    <Stack spacing={2.5}>
      <PageHeader title={t("admin.page.languages")} lead={t("admin.page.languages.lead")} actions={<LevelChoice level={level.kind} levels={levels} />} />
      <SectionCard title={t("admin.languages.list")} lead={installed?.locked_above ? t("admin.languages.locked") : level.kind === "platform" ? t("admin.languages.platform") : undefined}>
        <RowList label={t("admin.languages.list")}>
          {available.map(({ code, complete }) => {
            const on = spoken.includes(code);
            const fixed = code === BASE || code === current;
            const why = code === BASE ? t("admin.languages.base.why") : t("admin.languages.default.why");
            const own = languageNameOf(code);
            const local = languageName(code);
            return (
              <Row
                key={code}
                icon="language"
                title={own}
                meta={
                  <Stack direction="row" spacing={1} sx={{ alignItems: "center", flexWrap: "wrap", rowGap: 0.5 }}>
                    {local.toLocaleLowerCase(language) !== own.toLocaleLowerCase(language) ? <span>{local}</span> : null}
                    <span>{t("admin.languages.complete", { percent: number(Math.floor(complete * 100)) })}</span>
                    {code === BASE ? <StatusBadge label={t("admin.languages.base")} tone="neutral" /> : null}
                    {code === current ? <StatusBadge label={t("admin.languages.default")} tone="info" /> : null}
                  </Stack>
                }
                actions={
                  <Tooltip title={fixed && on ? why : ""}>
                    <span>
                      <Switch
                        checked={on}
                        disabled={!installed || installed.locked_above || (fixed && on) || busy !== null}
                        onChange={(event) => void toggle(code, event.target.checked)}
                        slotProps={{ input: { "aria-label": t("admin.languages.install.of", { language: own }) } }}
                      />
                    </span>
                  </Tooltip>
                }
              />
            );
          })}
        </RowList>
      </SectionCard>
      <SectionCard title={t("admin.languages.default.title")} lead={t("admin.languages.default.lead")}>
        <SelectField
          label={t("admin.languages.default.label")}
          width="medium"
          value={current}
          disabled={!fallback || fallback.locked_above || busy !== null}
          hint={fallback?.locked_above ? t("admin.languages.locked") : undefined}
          onChange={(code) => void choose(code)}
          options={spoken.map((code) => ({ value: code, label: languageNameOf(code) }))}
        />
      </SectionCard>
      {zone ? (
        <SectionCard title={t("admin.languages.zone.title")} lead={t("admin.languages.zone.lead")}>
          <SelectField
            label={t("admin.languages.zone.label")}
            width="medium"
            value={at}
            disabled={zone.locked_above || busy !== null}
            hint={zone.locked_above ? t("admin.languages.locked") : zone.origin.from === "default" ? t("admin.languages.zone.none") : undefined}
            onChange={(chosen) => void place(chosen)}
            options={zones}
          />
        </SectionCard>
      ) : null}
    </Stack>
  );
}
