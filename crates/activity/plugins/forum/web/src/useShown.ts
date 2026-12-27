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
 * Notes what a person has been shown of a discussion: each message whose end stays in the window for a moment while they
 * look at the page. What only passes by is not read. It is told to the campus together, a moment after they stop.
 */

import { useCallback, useEffect, useRef } from "react";

import { browserApi } from "@kampus/web/host/client";

import { type Messages, shownOf } from "./forum";

/** How long the end of a message stays in sight to be read, and how long it waits after the last change to tell, in milliseconds. */
const PAUSE = 1000;

/** `<Box ref={useShown(messages, !viewing)} data-message={id} />` on the end of each message. */
export function useShown(now: Messages, notes: boolean): (node: HTMLElement | null) => (() => void) | undefined {
  const latest = useRef(now);
  latest.current = now;
  /** The messages whose end is in sight, and since when. */
  const sight = useRef(new Map<string, number>());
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

  /** Counts a message as seen when it has been in sight long enough at a time. */
  const settle = useCallback((id: string, at: number) => {
    const since = sight.current.get(id);
    if (since !== undefined && at - since >= PAUSE) seen.current.add(id);
  }, []);
  /** Once nothing has moved for a moment, everything in sight has been there that long. */
  const wait = useCallback(() => {
    clearTimeout(timer.current);
    timer.current = setTimeout(() => {
      timer.current = undefined;
      for (const id of sight.current.keys()) seen.current.add(id);
      note();
    }, PAUSE);
  }, [note]);

  const observe = useCallback(() => {
    observer.current ??= new IntersectionObserver((entries) => {
      for (const { target, isIntersecting, time } of entries) {
        const id = (target as HTMLElement).dataset["message"];
        if (!id) continue;
        if (isIntersecting) {
          if (!sight.current.has(id)) sight.current.set(id, time);
        } else {
          settle(id, time);
          sight.current.delete(id);
        }
      }
      if (document.visibilityState === "visible") wait();
    });
    return observer.current;
  }, [settle, wait]);

  useEffect(() => {
    const now = () => performance.now();
    // Nobody reads a tab that is not in front: what was in sight counts until then, and again from when it comes back.
    const turned = () => {
      const visible = document.visibilityState === "visible";
      for (const id of sight.current.keys()) {
        if (visible) sight.current.set(id, now());
        else settle(id, now());
      }
      if (visible) wait();
      else {
        clearTimeout(timer.current);
        timer.current = undefined;
        note();
      }
    };
    document.addEventListener("visibilitychange", turned);
    return () => {
      document.removeEventListener("visibilitychange", turned);
      if (timer.current !== undefined) {
        clearTimeout(timer.current);
        for (const id of sight.current.keys()) settle(id, now());
        note();
      }
      observer.current?.disconnect();
      observer.current = null;
    };
  }, [note, settle, wait]);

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
