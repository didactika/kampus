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
 * The changes waiting on settings of one scope: kept as drafts until they are saved, each on the version it was read
 * on, a setting taken back to the value it inherits at once, and leaving the page with changes asked first.
 */

import { useState, type ReactNode } from "react";

import { useToast } from "@kampus/ui";

import { browserApi, versioned } from "../../../api/browser";
import { each } from "../../../api/each";
import { explain, fieldProblems } from "../../../api/explain";
import type { ScopeSetting } from "../../../api/types";
import { useI18n } from "../../../i18n/I18nProvider";
import { useLeaveGuard } from "../../shell/LeaveGuard";
import { useAction } from "../../shell/useAction";
import { problemOf, same } from "./format";
import type { Draft } from "./SettingItem";

/** What `useSettingDrafts` gives. */
export interface SettingDrafts {
  readonly drafts: ReadonlyMap<string, Draft>;
  /** What the server said of each change it refused, by the key of the setting. */
  readonly failed: ReadonlyMap<string, string>;
  readonly busy: boolean;
  /** Keeps a change of a setting, or drops it when it is back to the value saved. */
  readonly change: (setting: ScopeSetting, draft: Draft) => void;
  /** Saves every change, each on its own; those that fail stay. */
  readonly save: () => Promise<void>;
  /** Takes a setting back to the value it inherits. */
  readonly reset: (setting: ScopeSetting) => Promise<boolean>;
  /** Drops every change. */
  readonly discard: () => void;
  /** The question asked when leaving with changes. */
  readonly guard: ReactNode;
}

/** `const drafts = useSettingDrafts(settings, scope)` */
export function useSettingDrafts(settings: readonly ScopeSetting[], scope: string): SettingDrafts {
  const { t } = useI18n();
  const toast = useToast();
  const { busy, run } = useAction({ refresh: true });
  const [drafts, setDrafts] = useState<ReadonlyMap<string, Draft>>(new Map());
  const [failed, setFailed] = useState<ReadonlyMap<string, string>>(new Map());
  const guard = useLeaveGuard(drafts.size > 0);
  const path = (key: string) => `/settings/scopes/${scope}/${encodeURIComponent(key)}`;

  const change = (setting: ScopeSetting, draft: Draft) => {
    setFailed((current) => new Map([...current].filter(([key]) => key !== setting.key)));
    setDrafts((current) => {
      const next = new Map(current);
      if (same(draft.value, setting.value) && draft.locked === setting.locked) next.delete(setting.key);
      else next.set(setting.key, draft);
      return next;
    });
  };

  async function save() {
    if (settings.some((s) => drafts.has(s.key) && problemOf(s, drafts.get(s.key)!.value) !== null)) {
      toast(t("admin.invalid"), "danger");
      return;
    }
    await run(async () => {
      const waiting = settings.flatMap((setting) => (drafts.has(setting.key) ? [{ setting, draft: drafts.get(setting.key)! }] : []));
      const refused = await each(waiting, ({ setting, draft }) => browserApi(path(setting.key), { method: "PUT", headers: versioned(setting.version), body: { value: draft.value, locked: draft.locked } }));
      const problems = new Map(refused.map(({ item, failure }) => [item.setting.key, Object.values(fieldProblems(t, failure))[0] ?? explain(t, failure, {}, t("admin.failed.one")) ?? ""]));
      setFailed(problems);
      setDrafts((current) => new Map([...current].filter(([key]) => problems.has(key))));
      toast(problems.size ? t("admin.failed", { n: problems.size }) : t("admin.saved"), problems.size ? "danger" : "success");
    });
  }

  const reset = (setting: ScopeSetting) =>
    run(
      async () => {
        await browserApi(path(setting.key), { method: "DELETE" });
        setDrafts((current) => new Map([...current].filter(([key]) => key !== setting.key)));
      },
      { done: t("admin.reset.done") },
    );

  const discard = () => {
    setDrafts(new Map());
    setFailed(new Map());
  };

  return { drafts, failed, busy, change, save, reset, discard, guard };
}
