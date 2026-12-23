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

/** The names of the people of the conversations, asked for once each, however many conversations they are in. */

import { useEffect, useMemo, useState } from "react";

import { namesOf, type Names } from "./types";

/** How long a question that failed waits before it is asked again, in milliseconds. */
const AGAIN = 15_000;

/** `const { names, add } = useNames(accounts)`: the names of some accounts; one that shares nothing with the reader is empty. */
export function useNames(accounts: readonly string[]): { readonly names: Names; readonly add: (known: Names) => void } {
  const [names, setNames] = useState<Names>(new Map());
  const [turn, setTurn] = useState(0);
  const wanted = useMemo(() => [...new Set(accounts)].filter((account) => !names.has(account)).sort().join(","), [accounts, names]);

  useEffect(() => {
    if (!wanted) return undefined;
    const asked = wanted.split(",");
    let current = true;
    let timer: ReturnType<typeof setTimeout> | undefined;
    namesOf(asked).then(
      (found) => current && setNames((known) => new Map([...known, ...asked.map((account) => [account, found.get(account) ?? ""] as const)])),
      () => {
        if (current) timer = setTimeout(() => setTurn((n) => n + 1), AGAIN);
      },
    );
    return () => {
      current = false;
      clearTimeout(timer);
    };
  }, [wanted, turn]);

  return { names, add: (known) => setNames((before) => new Map([...before, ...known])) };
}
