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
 * What is wrong with a package that a campus does not take, told by item: the API names each as `terms[3].code` with the
 * rule it breaks, and the person reads the kind of the item, its name in the file and why it is not taken.
 */

import { ApiError } from "../../../api/problem";
import { textOr, type Translate } from "../../../i18n/translator";

/** Something wrong with an item of a package. */
export interface PackageProblem {
  /** The kind of the item, or none for the package itself. */
  readonly kind: string | null;
  /** The name of the item in the file, or none when the kind as a whole is wrong. */
  readonly item: string | null;
  /** Why it is not taken. */
  readonly why: string;
}

/** What an item of a package is known by, in the order it is looked for. */
const NAMES = ["name", "code", "page_kind", "kind"] as const;

/** An item of a file, whatever it holds. */
type Item = Readonly<Record<string, unknown>> | null;

/** The name of an item of the file: what it is known by, or its place in its list. */
function named(content: unknown, list: string, at: number): string {
  const item = (content as Readonly<Record<string, readonly Item[] | undefined>> | null)?.[list]?.[at];
  for (const name of NAMES) {
    const value = item?.[name];
    if (typeof value === "string" && value.trim()) return value;
  }
  return String(at + 1);
}

/** `packageProblems(t, failure, content)`: what the API refused of the package read from a file, each thing once. */
export function packageProblems(t: Translate, failure: unknown, content: unknown): readonly PackageProblem[] {
  if (!(failure instanceof ApiError)) return [];
  const problems = new Map<string, PackageProblem>();
  for (const { field, rule } of failure.fields) {
    const [, list = "", at] = /^(\w+)(?:\[(\d+)\])?/.exec(field) ?? [];
    const kind = list && list !== "format" ? list : null;
    const usual = textOr(t, `admin.packages.rule.${rule}`, textOr(t, `field.rule.${rule}`, t("field.rule.other")));
    const why = field === list ? textOr(t, `admin.packages.rule.${rule}.${kind ? "list" : "package"}`, usual) : usual;
    const problem = { kind, item: at === undefined ? null : named(content, list, Number(at)), why };
    problems.set(JSON.stringify(problem), problem);
  }
  return [...problems.values()];
}
