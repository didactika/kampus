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
 * Saving something as it changes: a moment after the last change, so several quick ones go together, and one save at a
 * time, so an older state never arrives after a newer one. What could not be saved stays pending.
 */

import { useCallback, useEffect, useRef, useState } from "react";

/** What `useAutosave` gives. */
export interface Autosave {
  /** Whether there is something not saved yet. */
  readonly pending: boolean;
  /** Says that something changed. */
  readonly touch: () => void;
  /** Saves what is pending now; answers whether everything is saved. */
  readonly flush: () => Promise<boolean>;
  /** Forgets what is pending, such as when everything goes back to how it was. */
  readonly drop: () => void;
}

/** `const { pending, touch, flush } = useAutosave(save)`: `save` keeps the state as it is when called, and answers whether it could. */
export function useAutosave(save: () => Promise<boolean>, pause = 400): Autosave {
  const [pending, setPending] = useState(false);
  const saving = useRef(save);
  saving.current = save;
  const timer = useRef<ReturnType<typeof setTimeout> | undefined>(undefined);
  const changed = useRef(false);
  const running = useRef<Promise<boolean> | null>(null);

  const flush = useCallback((): Promise<boolean> => {
    clearTimeout(timer.current);
    if (running.current) return running.current;
    const work = (async () => {
      let kept = true;
      while (kept && changed.current) {
        changed.current = false;
        kept = await saving.current();
        if (!kept) changed.current = true;
      }
      return kept;
    })();
    running.current = work.finally(() => {
      running.current = null;
      setPending(changed.current);
    });
    return running.current;
  }, []);

  const touch = useCallback(() => {
    changed.current = true;
    setPending(true);
    clearTimeout(timer.current);
    timer.current = setTimeout(() => void flush(), pause);
  }, [flush, pause]);

  const drop = useCallback(() => {
    clearTimeout(timer.current);
    changed.current = false;
    setPending(false);
  }, []);

  useEffect(() => () => clearTimeout(timer.current), []);
  return { pending, touch, flush, drop };
}
