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
 * The catalogue of a campus as the person sees it, read on the server: a page of it as the server finds it, how much it
 * holds, or the tree of its categories. Nothing reads every course of a campus: a course is found by searching.
 */

import type { Schema } from "@kampus/sdk";

import { isAbsent } from "../../api/problem";
import { serverApi } from "../../api/server";
import type { Category } from "../../api/types";

/** What the server found in a catalogue: a page of courses with its facets, orders, card fields and saved searches. */
export type CatalogueAnswer = Schema<"Catalogue">;

/** A course of a page of the catalogue. */
export type CatalogueItem = Schema<"CatalogueItem">;

/** A value of a facet, with the values under it when it is a category. */
export type CatalogueFacetValue = Schema<"FacetValue">;

/** A code with what it says: an order, a field of a card or a saved search. */
export type CatalogueLabel = Schema<"Labelled">;

/** The parameters of the address of a page that the server searches a catalogue with. */
const SEARCHED = ["q", "category", "state", "language", "sort", "page", "size", "search"];

/**
 * The catalogue of a campus as the server finds it for the parameters of an address, in the language of the reader;
 * the fresh catalogue when the parameters ask for something the catalogue does not offer.
 */
export async function searchCatalogue(campus: string, asked: URLSearchParams, language: string): Promise<CatalogueAnswer> {
  const params = new URLSearchParams();
  for (const [name, value] of asked) {
    if (SEARCHED.includes(name) || name.startsWith("field.")) params.append(name, value);
  }
  params.set("locale", language);
  const base = `/courses/campuses/${encodeURIComponent(campus)}/catalogue`;
  try {
    return await serverApi<CatalogueAnswer>(`${base}?${params.toString()}`);
  } catch (failure) {
    if (!isAbsent(failure)) throw failure;
    return serverApi<CatalogueAnswer>(`${base}?locale=${encodeURIComponent(language)}`);
  }
}

/** A category with the names of the categories above it. */
export interface CatalogueCategory {
  readonly id: string;
  readonly name: string;
  /** Its scope, where roles are held and templates reach. */
  readonly scope: string;
  /** Its names from the top, such as "Science / Physics". */
  readonly path: string;
}

/** The deepest level of categories read. */
const DEPTH = 8;

/** The categories of a campus, depth first, each with its path. */
export async function categoriesOf(campus: string): Promise<CatalogueCategory[]> {
  const found: CatalogueCategory[] = [];
  let level: { readonly id: string | null; readonly path: string }[] = [{ id: null, path: "" }];
  for (let depth = 0; depth < DEPTH && level.length > 0; depth += 1) {
    const children = await Promise.all(
      level.map(async (parent) => {
        const query = parent.id ? `?parent=${encodeURIComponent(parent.id)}` : "";
        const list = await serverApi<Category[]>(`/courses/campuses/${encodeURIComponent(campus)}/categories${query}`);
        return list.map((c) => ({ id: c.id, name: c.name, scope: c.scope, path: parent.path ? `${parent.path} / ${c.name}` : c.name }));
      }),
    );
    const next = children.flat();
    found.push(...next);
    level = next;
  }
  return found;
}

/** How much the catalogue of a campus holds for the person. */
export interface CatalogueCount {
  readonly courses: number;
  /** How many categories hold some course; null where the catalogue does not tell its courses by category. */
  readonly categories: number | null;
}

/** How many values a facet has, those under others included. */
function valuesOf(values: readonly CatalogueFacetValue[]): number {
  return values.reduce((n, value) => n + 1 + valuesOf(value.children ?? []), 0);
}

/** How many courses and categories the catalogue of a campus holds, told by its first page. */
export async function catalogueCount(campus: string, language: string): Promise<CatalogueCount> {
  const { total, facets } = await searchCatalogue(campus, new URLSearchParams(), language);
  const facet = facets.find((one) => one.kind === "category");
  return { courses: total, categories: facet ? valuesOf(facet.values) : null };
}
