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

/** What the administration of the catalogue reads: its lists, the custom fields they take and its saved searches. */

import type { Schema } from "@kampus/sdk";

/** The lists of a catalogue, in the order they are shown. */
export const LISTS = ["facets", "card", "sorts"] as const;

/** A list of a catalogue. */
export type ListName = (typeof LISTS)[number];

/** The configuration of a catalogue as it applies. */
export type CatalogueConfigView = Schema<"CatalogueConfig">;

/** An entry of a list as written: a custom field or an attribute of a course. */
export interface ConfigEntry {
  readonly field: string | null;
  readonly attribute: string | null;
  readonly descending: boolean;
}

/** A public custom field of courses. */
export interface PublicField {
  readonly id: string;
  readonly code: string;
  readonly name: string;
  readonly type: string;
}

/** A saved search of a catalogue. */
export type SavedSearchView = Schema<"SavedSearch">;
