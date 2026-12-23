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
 * What a form is changing of something the server keeps. It follows the server: once what was changed is saved or given
 * up, the next time the page is read the form shows what the server then says, such as the value inherited from above
 * after going back to it. Changes not saved are never lost to a page that is read again.
 */

import { useCallback, useState } from "react";

/** What a form holds: what the server said, what the person has now, and the last thing the server said. */
export interface Drafting<T> {
  readonly base: T;
  readonly draft: T;
  /** The base as text, to notice when the server says something else. */
  readonly said: string;
}

/** Whether a draft differs from what it started from. */
export const isDirty = <T,>(state: Drafting<T>): boolean => !same(state.draft, state.base);

/** Whether two values are the same. */
const same = (a: unknown, b: unknown) => JSON.stringify(a) === JSON.stringify(b);

/** Whether a value is a set of fields, each followed on its own. */
const isFields = (value: unknown): value is Readonly<Record<string, unknown>> => typeof value === "object" && value !== null && !Array.isArray(value);

/**
 * The form when the server says something again: each field the person changed stays as they have it and the others
 * follow the server; what is not made of fields, such as a list, is followed or kept whole.
 */
export function followed<T>(state: Drafting<T>, saved: T): Drafting<T> {
  const said = JSON.stringify(saved);
  if (said === state.said) return state;
  const { base, draft } = state;
  if (!isDirty(state)) return { base: saved, draft: saved, said };
  if (!isFields(base) || !isFields(draft) || !isFields(saved)) return { base: saved, draft, said };
  const fields = Object.keys({ ...saved, ...draft }).map((field) => [field, same(draft[field], base[field]) ? saved[field] : draft[field]]);
  return { base: saved, draft: Object.fromEntries(fields) as T, said };
}

/** What `useDraft` gives. */
export interface UseDraft<T> {
  readonly draft: T;
  readonly change: (next: T | ((current: T) => T)) => void;
  /** Whether there is anything to save. */
  readonly dirty: boolean;
  /** Gives the changes up. */
  readonly discard: () => void;
  /** Says what the server has just kept, so the form follows what it says next; what was changed since stays to save. */
  readonly settle: (kept: T) => void;
}

/** `const { draft, change, dirty, discard, settle } = useDraft(saved)`, where `saved` is what the server gave the page. */
export function useDraft<T>(saved: T): UseDraft<T> {
  const [state, setState] = useState<Drafting<T>>(() => ({ base: saved, draft: saved, said: JSON.stringify(saved) }));
  const now = followed(state, saved);
  if (now !== state) setState(now);
  const change = useCallback((next: T | ((current: T) => T)) => setState((s) => ({ ...s, draft: typeof next === "function" ? (next as (current: T) => T)(s.draft) : next })), []);
  const discard = useCallback(() => setState((s) => ({ ...s, draft: s.base })), []);
  const settle = useCallback((kept: T) => setState((s) => ({ ...s, base: kept })), []);
  return { draft: now.draft, change, dirty: isDirty(now), discard, settle };
}
