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
 * Running a change the person asked for: busy while it runs, its result told in a toast, the page read again when what
 * it shows changed, and each field the API refused told under it. Every button and form that changes something goes
 * through here, so they all behave the same and a failure is told in the same words everywhere.
 */

import { useRouter } from "next/navigation";
import { useCallback, useMemo, useRef, useState, useTransition } from "react";

import { useToast } from "@kampus/ui";

import { explain, fieldProblems, type Words } from "../../api/explain";
import { ApiError } from "../../api/problem";
import { useI18n } from "../../i18n/I18nProvider";

/** How the end of a change is told. */
export interface Ending {
  /** What is said once it is done; nothing when what it did is seen. */
  readonly done?: string;
  /** The words for the failures expected, by code of the problem or by status, such as `"409"`. */
  readonly words?: Words;
  /**
   * What is said when what it changes is no longer as it was read, because someone else changed it meanwhile. The page
   * is then read again, so it shows what there is now.
   */
  readonly stale?: string;
  /** What is said of any other failure; the general message when not given. */
  readonly otherwise?: string;
  /** Whether the page is read again once it is done. */
  readonly refresh?: boolean;
}

/** A change being run, and what was wrong with the last one. */
export interface Action {
  /** Whether a change is running. */
  readonly busy: boolean;
  /**
   * Whether the page is being read again after a change. What it shows is still what there was, and a row that goes to
   * another list is taken away and drawn there: a menu opened on it meanwhile would close under the hand of the person.
   */
  readonly refreshing: boolean;
  /**
   * Runs a change and tells how it ended; answers whether it was done. What follows from it (closing a dialog, keeping
   * what the API answered) goes in the change itself, after the request.
   */
  readonly run: (change: () => Promise<unknown>, ending?: Ending) => Promise<boolean>;
  /** What is wrong with each field the API refused, by its name in the request, until the person changes it. */
  readonly problems: Readonly<Record<string, string>>;
  /** Forgets what was wrong with a field, or with every one. */
  readonly forget: (field?: string) => void;
}

/** No field is wrong. */
const NONE: Readonly<Record<string, string>> = {};

/**
 * `const { busy, run } = useAction({ refresh: true })`, then
 * `run(() => browserApi("/…", { method: "DELETE" }), { done: t("…") })`. What is given to the hook applies to every
 * change it runs, unless the change says otherwise.
 */
export function useAction(usual: Ending = {}): Action {
  const { t } = useI18n();
  const toast = useToast();
  const router = useRouter();
  const [running, setRunning] = useState(0);
  const [refreshing, startRefresh] = useTransition();
  const [problems, setProblems] = useState(NONE);
  const defaults = useRef(usual);
  defaults.current = usual;

  const run = useCallback(
    async (change: () => Promise<unknown>, own: Ending = {}) => {
      const ending = { ...defaults.current, ...own };
      setRunning((n) => n + 1);
      setProblems(NONE);
      try {
        await change();
        if (ending.done) toast(ending.done, "success");
        if (ending.refresh) startRefresh(() => router.refresh());
        return true;
      } catch (failure) {
        setProblems(fieldProblems(t, failure));
        const stale = ending.stale !== undefined && failure instanceof ApiError && failure.status === 412;
        const message = stale ? ending.stale : explain(t, failure, ending.words, ending.otherwise);
        if (message) toast(message, "danger");
        if (stale) startRefresh(() => router.refresh());
        return false;
      } finally {
        setRunning((n) => n - 1);
      }
    },
    [router, t, toast],
  );
  const forget = useCallback((field?: string) => {
    setProblems((known) => {
      if (field === undefined) return NONE;
      if (!(field in known)) return known;
      const { [field]: _, ...rest } = known;
      return rest;
    });
  }, []);
  const busy = running > 0;
  return useMemo(() => ({ busy, refreshing, run, problems, forget }), [busy, refreshing, run, problems, forget]);
}
