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

/** What has to happen before a category of grades is deleted: the API deletes only one that holds nothing. */

import type { CategoryView, RecordView } from "./types";

/** What a category holds and what stands in the way of deleting it. */
export interface CategoryRemoval {
  /** The records that move to the category above, in their order. */
  readonly moving: readonly RecordView[];
  /** The names of the categories it holds, which cannot move, so they are deleted first. */
  readonly categories: readonly string[];
  /** The names of its locked records, which cannot move until they are unlocked. */
  readonly locked: readonly string[];
}

/** `removalOf(category, records, categories)`: what deleting a category asks for. */
export function removalOf(category: CategoryView, records: readonly RecordView[], categories: readonly CategoryView[]): CategoryRemoval {
  // The totals of the categories it holds go with them.
  const held = records.filter((record) => record.category === category.id && !record.kind.endsWith("total"));
  return {
    moving: held,
    categories: categories.filter((other) => other.parent === category.id).map((other) => other.name),
    locked: held.filter((record) => record.locked_at).map((record) => record.title),
  };
}
