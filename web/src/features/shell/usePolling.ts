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
 * Asking the API again every so often for what changes without the person, such as new messages: only while the page is
 * in sight and the device has a connection, at once when the person comes back to it, less and less often while it
 * fails, and never twice at the same time. The wait varies a little, so the browsers of a campus do not ask together.
 */

import { useEffect, useRef } from "react";

/** The longest wait after failures, as many times the usual one. */
const LONGEST = 16;

/** How much of a wait varies. */
const JITTER = 0.2;

/** `waitAfter(10_000, 0)`: how long to wait before asking again after some failures in a row, without the variation. */
export function waitAfter(every: number, failures: number): number {
  return every * Math.min(2 ** failures, LONGEST);
}

/** `usePolling(readMessages, 10_000)`: runs `ask` every so many milliseconds; none while `every` is null. */
export function usePolling(ask: () => Promise<unknown>, every: number | null): void {
  const asking = useRef(ask);
  asking.current = ask;

  useEffect(() => {
    if (every === null) return undefined;
    let timer: ReturnType<typeof setTimeout> | undefined;
    let running = false;
    let stopped = false;
    let failures = 0;
    let last = Date.now();
    const away = () => document.visibilityState === "hidden" || !navigator.onLine;

    const plan = () => {
      clearTimeout(timer);
      if (stopped || away()) return;
      const wait = waitAfter(every, failures) * (1 + (Math.random() - 0.5) * JITTER);
      timer = setTimeout(() => void turn(), Math.max(0, last + wait - Date.now()));
    };
    const turn = async () => {
      if (running || stopped || away()) return;
      running = true;
      try {
        await asking.current();
        failures = 0;
      } catch {
        failures += 1;
      } finally {
        running = false;
        last = Date.now();
        plan();
      }
    };

    plan();
    document.addEventListener("visibilitychange", plan);
    window.addEventListener("online", plan);
    window.addEventListener("offline", plan);
    return () => {
      stopped = true;
      clearTimeout(timer);
      document.removeEventListener("visibilitychange", plan);
      window.removeEventListener("online", plan);
      window.removeEventListener("offline", plan);
    };
  }, [every]);
}
