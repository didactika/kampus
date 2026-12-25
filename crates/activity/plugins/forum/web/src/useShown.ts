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
// @package   kampus-activity-forum
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

"use client";

/**
 * Notes what a person has been shown of a discussion: the end of each message, once it is in the window while they look at
 * the page. It is told to the campus a moment after they stop, so nothing is read by passing over it fast.
 */

import { useCallback, useEffect, useRef } from "react";

import { browserApi } from "@kampus/web/host/client";

import { type Messages, shownOf } from "./forum";

/** How long it waits after the last message that came into sight, in milliseconds. */
const PAUSE = 1000;

/** `<Box ref={useShown(messages, !viewing)} data-message={id} />` on the end of each message. */
export function useShown(now: Messages, notes: boolean): (node: HTMLElement | null) => (() => void) | undefined {
  const latest = useRef(now);
  latest.current = now;
  const seen = useRef(new Set<string>());
  const noted = useRef(new Set<string>());
  const timer = useRef<ReturnType<typeof setTimeout> | undefined>(undefined);
  const observer = useRef<IntersectionObserver | null>(null);

  const note = useCallback(() => {
    const { discussion, items } = latest.current;
    // One without answers is read by opening it.
    const runs = items.length ? shownOf(latest.current, seen.current) : [{ from: null, through: null }];
    for (const run of runs) {
      const what = JSON.stringify(run);
      if (noted.current.has(what)) continue;
      noted.current.add(what);
      browserApi(`/activity_forum/discussions/${discussion.id}/reading`, { method: "POST", body: run }).catch(() => noted.current.delete(what));
    }
  }, []);

  const observe = useCallback(() => {
    observer.current ??= new IntersectionObserver((entries) => {
      if (document.visibilityState !== "visible") return;
      for (const entry of entries) {
        const id = (entry.target as HTMLElement).dataset["message"];
        if (entry.isIntersecting && id) seen.current.add(id);
      }
      clearTimeout(timer.current);
      timer.current = setTimeout(note, PAUSE);
    });
    return observer.current;
  }, [note]);

  useEffect(
    () => () => {
      if (timer.current !== undefined) {
        clearTimeout(timer.current);
        note();
      }
      observer.current?.disconnect();
      observer.current = null;
    },
    [note],
  );

  return useCallback(
    (node: HTMLElement | null) => {
      if (!node || !notes) return undefined;
      const watching = observe();
      watching.observe(node);
      return () => watching.unobserve(node);
    },
    [notes, observe],
  );
}
