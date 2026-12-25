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
// @package   kampus-activity-assignment
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------
/** The grades of several people given at once: how each is written, how they are sent and what is said of one not kept. */

import type { Schema } from "@kampus/sdk";
import { browserApi } from "@kampus/web/host/client";

/** The grade of a person as it is sent. */
export interface Quick {
  /** What their work is asked for by. */
  readonly key: string;
  /** The versions of the work and of its grade, as they were read. */
  readonly work_version: number;
  readonly version: number;
  /** The grade; none takes the one there is away. */
  readonly value: string | null;
}

/** What became of it. */
export type Outcome = Schema<"ActivityAssignmentOutcome">;

/** Why a grade was not kept. */
export type Refused = NonNullable<Outcome["refused"]>;

/** How many are sent in one request. */
const AT_ONCE = 100;

/** `gradeOf("7,5", 10)`: a grade as the API takes it, none for an empty one; nothing at all when it is no grade between 0 and the highest. */
export function gradeOf(text: string, max: string | number): { readonly value: string | null } | null {
  const value = text.trim().replace(",", ".");
  if (value === "") return { value: null };
  return /^\d+(\.\d+)?$/.test(value) && Number(value) <= Number(max) ? { value } : null;
}

/** `partsOf([1, 2, 3], 2)`: a list in parts of at most so many. */
export function partsOf<T>(list: readonly T[], most: number): readonly (readonly T[])[] {
  return Array.from({ length: Math.ceil(list.length / most) }, (_, part) => list.slice(part * most, (part + 1) * most));
}

/** Sends some grades, however many they are, telling how many went; answers those that were not kept, with why. */
export async function giveGrades(module: string, grades: readonly Quick[], onSent: (sent: number) => void = () => {}): Promise<ReadonlyMap<string, Refused>> {
  const refused = new Map<string, Refused>();
  let sent = 0;
  for (const part of partsOf(grades, AT_ONCE)) {
    const outcomes = await browserApi<readonly Outcome[]>(`/activity_assignment/assignments/${module}/submissions/grades`, { method: "POST", body: { grades: part } });
    for (const one of outcomes) if (one.refused) refused.set(one.key, one.refused);
    sent += part.length;
    onSent(sent);
  }
  return refused;
}
