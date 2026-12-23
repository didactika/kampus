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

/** Asking the API for the same thing of several, a few at a time, each on its own: one that fails does not stop the rest. */

/** One of them that failed. */
export interface Failed<T> {
  readonly item: T;
  readonly failure: unknown;
}

/** How many are asked for at the same time, unless said otherwise. */
const AT_ONCE = 4;

/**
 * `const failed = await each(accounts, (id) => browserApi(…))`: runs a change for each item and answers those that
 * failed, in their order. `atOnce: 1` keeps the order of the changes; `onDone` is told how many are over.
 */
export async function each<T>(items: readonly T[], run: (item: T) => Promise<unknown>, { atOnce = AT_ONCE, onDone }: { readonly atOnce?: number; readonly onDone?: (over: number) => void } = {}): Promise<Failed<T>[]> {
  const failures = new Map<number, Failed<T>>();
  let next = 0;
  let over = 0;
  const worker = async () => {
    while (next < items.length) {
      const at = next++;
      const item = items[at]!;
      try {
        await run(item);
      } catch (failure) {
        failures.set(at, { item, failure });
      }
      over += 1;
      onDone?.(over);
    }
  };
  await Promise.all(Array.from({ length: Math.min(atOnce, items.length) }, worker));
  return [...failures.entries()].sort(([a], [b]) => a - b).map(([, failed]) => failed);
}
