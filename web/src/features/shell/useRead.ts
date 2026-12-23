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
 * Reading from the API what a component shows after the page is drawn: a dialog that opens, a list that is searched.
 * An answer that arrives after a newer question is dropped, so what shows is always what was asked for last.
 */

import { useCallback, useEffect, useRef, useState } from "react";

import { browserApi } from "../../api/browser";

/** What was read. */
export interface Read<T> {
  /** The last answer, or nothing while the first is read; the answer to one question never shows under another. */
  readonly data: T | undefined;
  /** Whether an answer is on its way. */
  readonly reading: boolean;
  /** The failure of the last question, if it failed. */
  readonly failure: unknown;
  /** Asks again, keeping what shows meanwhile. */
  readonly again: () => void;
}

/** An answer with the question it is for. */
interface Answer<T> {
  readonly key: string;
  readonly data?: T;
  readonly failure?: unknown;
}

/**
 * `useRead<Group[]>(open ? "/users/…" : null)`: the answer of an address, read again when it changes; nothing is read
 * for null. What is read may be made of several requests with `load`, which is given the address.
 */
export function useRead<T>(address: string | null, load: (address: string) => Promise<T> = browserApi<T>): Read<T> {
  const [answer, setAnswer] = useState<Answer<T> | null>(null);
  const [reading, setReading] = useState(false);
  const [turn, setTurn] = useState(0);
  const loader = useRef(load);
  loader.current = load;

  useEffect(() => {
    if (address === null) {
      setAnswer(null);
      setReading(false);
      return undefined;
    }
    let current = true;
    setReading(true);
    loader
      .current(address)
      .then(
        (data) => current && setAnswer({ key: address, data }),
        (failure: unknown) => current && setAnswer((known) => ({ ...(known?.key === address ? known : {}), key: address, failure })),
      )
      .finally(() => current && setReading(false));
    return () => {
      current = false;
    };
  }, [address, turn]);

  const again = useCallback(() => setTurn((n) => n + 1), []);
  const own = answer?.key === address ? answer : null;
  return { data: own?.data, reading: reading || (address !== null && own === null), failure: own?.failure, again };
}

/** `useSettled(words, 250)`: a value once it stopped changing for some milliseconds, such as the words of a search. */
export function useSettled<T>(value: T, pause = 250): T {
  const [settled, setSettled] = useState(value);
  useEffect(() => {
    const timer = setTimeout(() => setSettled(value), pause);
    return () => clearTimeout(timer);
  }, [value, pause]);
  return settled;
}
