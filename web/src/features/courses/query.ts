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

/**
 * What the person asks of the catalogue (search, categories, states, languages, choices of custom fields, order,
 * layout, page and its size, or a saved search to start from), read from and written to the address of the page so a
 * view can be shared and comes back, and sent to the server, which searches.
 */

/** The layouts of the catalogue. */
export const VIEWS = ["grid", "list"] as const;

/** A layout of the catalogue. */
export type CatalogueView = (typeof VIEWS)[number];

/** What the person asks of the catalogue. */
export interface CatalogueQuery {
  readonly q: string;
  readonly categories: readonly string[];
  readonly states: readonly string[];
  readonly languages: readonly string[];
  /** The choices asked of each custom field, by the code of the field. */
  readonly fields: Readonly<Record<string, readonly string[]>>;
  /** The code of an order the catalogue offers; its own first one when empty. */
  readonly sort: string;
  /** The layout; the one of the catalogue when empty. */
  readonly view: CatalogueView | "";
  /** The page, from 0. */
  readonly page: number;
  /** The size of page, 0 for every course; the one of the catalogue when null. */
  readonly size: number | null;
  /** The code of a saved search the query starts from. */
  readonly search: string;
}

/** The query of a fresh catalogue. */
export const FRESH: CatalogueQuery = { q: "", categories: [], states: [], languages: [], fields: {}, sort: "", view: "", page: 0, size: null, search: "" };

/** The prefix of the parameter of a custom field. */
const FIELD = "field.";

/** A whole number at least 0, or the fallback. */
function whole<T>(value: string | null, fallback: T): number | T {
  if (value === null || value === "") return fallback;
  const n = Number(value);
  return Number.isInteger(n) && n >= 0 ? n : fallback;
}

/** The query in the parameters of an address; the page there counts from 1. */
export function readQuery(params: URLSearchParams): CatalogueQuery {
  const fields: Record<string, string[]> = {};
  for (const [name, value] of params) {
    if (name.startsWith(FIELD) && name.length > FIELD.length) (fields[name.slice(FIELD.length)] ??= []).push(value);
  }
  const view = params.get("view");
  return {
    q: params.get("q") ?? "",
    categories: params.getAll("category"),
    states: params.getAll("state"),
    languages: params.getAll("language"),
    fields,
    sort: params.get("sort") ?? "",
    view: VIEWS.includes(view as CatalogueView) ? (view as CatalogueView) : "",
    page: Math.max(0, whole(params.get("page"), 1) - 1),
    size: whole(params.get("size"), null),
    search: params.get("search") ?? "",
  };
}

/** The parameters of an address for a query, leaving out what the catalogue decides. */
export function writeQuery(query: CatalogueQuery): URLSearchParams {
  const params = new URLSearchParams();
  if (query.search) params.set("search", query.search);
  if (query.q) params.set("q", query.q);
  for (const id of query.categories) params.append("category", id);
  for (const state of query.states) params.append("state", state);
  for (const language of query.languages) params.append("language", language);
  for (const [code, values] of Object.entries(query.fields)) {
    for (const value of values) params.append(`${FIELD}${code}`, value);
  }
  if (query.sort) params.set("sort", query.sort);
  if (query.view) params.set("view", query.view);
  if (query.page > 0) params.set("page", String(query.page + 1));
  if (query.size !== null) params.set("size", String(query.size));
  return params;
}

/** The parameters the server searches with: those of the address without the layout, and the language of the reader. */
export function searchParams(query: CatalogueQuery, language: string): URLSearchParams {
  const params = writeQuery({ ...query, view: "" });
  params.set("locale", language);
  return params;
}

/** How many filters a query narrows by. */
export function narrowing(query: CatalogueQuery): number {
  return query.categories.length + query.states.length + query.languages.length + Object.values(query.fields).reduce((n, values) => n + values.length, 0);
}
