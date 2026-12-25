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
// @package   kampus-activity-choice
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

/** What the pages of a choice share: what they read, and where the list of who chose what is read. */

import type { Schema } from "@kampus/sdk";
import { listAddress, type PageAddress } from "@kampus/web/host/lists";

/** A choice as the person finds it. */
export type Choice = Schema<"ActivityChoiceChoice">;

/** One of its options. */
export type Option = Schema<"ActivityChoiceChoiceOption">;

/** Somebody expected to choose and what they chose. */
export type Answerer = Schema<"ActivityChoiceAnswerer">;

/** A page of them. */
export type Answerers = Schema<"ActivityChoiceAnswerers">;

/** What the list of who chose what shows when nobody asks anything: everybody. */
export const EVERYBODY = { q: "", show: "all", group: "" } as const;

/**
 * Where the pages of the list are read. What it shows is `all`, those who `answered`, those `missing`, or those of an
 * option by its identifier.
 */
export function answersAddress(module: string, { q, show, group }: Readonly<Record<keyof typeof EVERYBODY, string>>): PageAddress {
  const all = show === "all";
  const answered = show === "answered" ? "true" : show === "missing" ? "false" : undefined;
  return listAddress(`/activity_choice/choices/${module}/people`, { search: q, group, answered, option: all || answered ? undefined : show });
}

/** `share(3, 12)`: how much of a whole some are, from 0 to 1; nothing of nobody. */
export function share(value: number, total: number): number {
  return total > 0 ? value / total : 0;
}
