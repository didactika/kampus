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

import { useRouter } from "next/navigation";
import { useState, type ReactNode } from "react";

import { useToast } from "@kampus/ui";

import { browserApi } from "../../../api/browser";
import { ApiError } from "../../../api/problem";
import type { ScopeSetting } from "../../../api/types";
import { useI18n } from "../../../i18n/I18nProvider";
import { useLeaveGuard } from "../../shell/LeaveGuard";
import { problemOf, same } from "./format";
import type { Draft } from "./SettingItem";

/** What `useSettingDrafts` gives. */
export interface SettingDrafts {
  readonly drafts: ReadonlyMap<string, Draft>;
  readonly failed: ReadonlyMap<string, string>;
  readonly busy: boolean;
  /** Keeps a change of a setting, or drops it when it is back to the value saved. */
  readonly change: (setting: ScopeSetting, draft: Draft) => void;
  /** Saves every change, each on its own; those that fail stay. */
  readonly save: () => Promise<void>;
  /** Takes a setting back to the value it inherits. */
  readonly reset: (setting: ScopeSetting) => Promise<void>;
  /** Drops every change. */
  readonly discard: () => void;
  /** The question asked when leaving with changes. */
  readonly guard: ReactNode;
}

/** `const drafts = useSettingDrafts(settings, scope)` */
export function useSettingDrafts(settings: readonly ScopeSetting[], scope: string): SettingDrafts {
  const { t } = useI18n();
  const router = useRouter();
  const toast = useToast();
  const [drafts, setDrafts] = useState<ReadonlyMap<string, Draft>>(new Map());
  const [failed, setFailed] = useState<ReadonlyMap<string, string>>(new Map());
  const [busy, setBusy] = useState(false);
  const guard = useLeaveGuard(drafts.size > 0);
  const path = (key: string) => `/settings/scopes/${scope}/${encodeURIComponent(key)}`;

  const change = (setting: ScopeSetting, draft: Draft) =>
    setDrafts((current) => {
      const next = new Map(current);
      if (same(draft.value, setting.value) && draft.locked === setting.locked) next.delete(setting.key);
      else next.set(setting.key, draft);
      return next;
    });

  async function save() {
    if (settings.some((s) => drafts.has(s.key) && problemOf(s, drafts.get(s.key)!.value) !== null)) {
      toast(t("admin.invalid"), "danger");
      return;
    }
    setBusy(true);
    const problems = new Map<string, string>();
    for (const setting of settings) {
      const draft = drafts.get(setting.key);
      if (!draft) continue;
      try {
        await browserApi<ScopeSetting>(path(setting.key), {
          method: "PUT",
          headers: { "If-Match": `"${setting.version}"` },
          body: { value: draft.value, locked: draft.locked },
        });
      } catch (error) {
        problems.set(setting.key, error instanceof ApiError ? error.status.toString() : "error");
      }
    }
    setFailed(problems);
    setDrafts((current) => new Map([...current].filter(([key]) => problems.has(key))));
    setBusy(false);
    toast(problems.size ? t("admin.failed", { n: problems.size }) : t("admin.saved"), problems.size ? "danger" : "success");
    router.refresh();
  }

  async function reset(setting: ScopeSetting) {
    setBusy(true);
    try {
      await browserApi<ScopeSetting>(path(setting.key), { method: "DELETE" });
      setDrafts((current) => new Map([...current].filter(([key]) => key !== setting.key)));
      toast(t("admin.reset.done"), "success");
      router.refresh();
    } catch {
      toast(t("error.generic"), "danger");
    } finally {
      setBusy(false);
    }
  }

  const discard = () => {
    setDrafts(new Map());
    setFailed(new Map());
  };

  return { drafts, failed, busy, change, save, reset, discard, guard };
}
