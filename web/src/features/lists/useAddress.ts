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
 * What a person asks of a list (its search, its filters) kept in the address, so the view can be shared and is there
 * when they come back from what they opened in it. What is typed shows at once; the address follows.
 */

import { useSearchParams } from "next/navigation";
import { useCallback, useEffect, useRef, useState } from "react";

/** `written("tab=people&q=ada", { q: "", status: "all" }, { q: "lin", status: "all" })`: an address with some values, leaving out the usual ones and keeping its other parameters. */
export function written<K extends string>(address: string, usual: Readonly<Record<K, string>>, values: Readonly<Record<K, string>>): string {
  const params = new URLSearchParams(address);
  for (const name of Object.keys(usual) as K[]) {
    if (values[name] === usual[name]) params.delete(name);
    else params.set(name, values[name]);
  }
  return params.toString();
}

/** `readFrom("q=ada", { q: "", status: "all" })`: the values of an address, the usual ones where it says none. */
export function readFrom<K extends string>(address: string, usual: Readonly<Record<K, string>>): Record<K, string> {
  const params = new URLSearchParams(address);
  return Object.fromEntries((Object.keys(usual) as K[]).map((name) => [name, params.get(name) ?? usual[name]])) as Record<K, string>;
}

/** `const [asked, ask] = useAddress(USUAL)`, with `USUAL` a constant such as `{ q: "", status: "all" }`; `ask({ q: "ada" })` changes some. */
export function useAddress<K extends string>(usual: Readonly<Record<K, string>>): readonly [Readonly<Record<K, string>>, (change: Partial<Record<K, string>>) => void] {
  const address = useSearchParams().toString();
  const [values, setValues] = useState(() => readFrom(address, usual));
  const latest = useRef({ values, address });
  latest.current.values = values;

  const ask = useCallback(
    (change: Partial<Record<K, string>>) => {
      const next = { ...latest.current.values, ...change };
      const text = written(window.location.search, usual, next);
      latest.current = { values: next, address: text };
      setValues(next);
      window.history.replaceState(null, "", text ? `?${text}` : window.location.pathname);
    },
    [usual],
  );
  // An address reached another way, such as a link to the list, says what is asked.
  useEffect(() => {
    if (address === latest.current.address) return;
    latest.current.address = address;
    setValues(readFrom(address, usual));
  }, [address, usual]);
  return [values, ask];
}
