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
 * The access conditions of a course module as the editor writes them: a list of conditions, each of a kind with its
 * parameters and perhaps turned around, that all or any must hold; read from and written to the tree the API keeps.
 */

/** The kinds of condition the editor offers, in order. */
export const KINDS = ["activities.date", "activities.group", "activities.profile", "progress.state", "records.grade"] as const;

/** A kind of condition. */
export type Kind = (typeof KINDS)[number];

/** The fields of a profile a condition compares, and how. */
export const PROFILE_FIELDS = ["given_name", "family_name", "display_name", "language_code", "time_zone"] as const;
export const PROFILE_OPERATORS = ["is", "is_not", "contains", "starts_with", "ends_with", "empty", "not_empty"] as const;

/** Where another course module must stand. */
export const STATES = ["done", "not_done", "passed", "failed"] as const;

/** A condition of the list. */
export interface Condition {
  readonly key: number;
  readonly kind: Kind;
  /** Whether it must not hold. */
  readonly negated: boolean;
  readonly params: Readonly<Record<string, unknown>>;
}

/** A node of the tree of the API. */
export interface Node {
  readonly operator: "all" | "any" | "not" | "leaf";
  readonly kind?: string | null;
  readonly params?: unknown;
  readonly children?: readonly Node[];
  readonly broken?: boolean;
}

/** What the editor reads of a tree: how its conditions combine, and them; null for a tree it cannot show as a list. */
export interface Listed {
  readonly combine: "all" | "any";
  readonly conditions: readonly Condition[];
}

let counter = 0;

/** A new condition of a kind, with its parameters empty. */
export function blank(kind: Kind): Condition {
  counter += 1;
  return { key: counter, kind, negated: false, params: {} };
}

/** The list of a tree: one level of leaves, or of leaves turned around; null for a deeper tree. */
export function listOf(tree: Node): Listed | null {
  const combine = tree.operator === "any" ? "any" : "all";
  if (tree.operator === "leaf" || tree.operator === "not") return listOf({ operator: "all", children: [tree] });
  const conditions: Condition[] = [];
  for (const child of tree.children ?? []) {
    const negated = child.operator === "not";
    const leaf = negated ? child.children?.[0] : child;
    if (!leaf || leaf.operator !== "leaf" || !KINDS.includes(leaf.kind as Kind)) return null;
    counter += 1;
    conditions.push({ key: counter, kind: leaf.kind as Kind, negated, params: (leaf.params ?? {}) as Record<string, unknown> });
  }
  return { combine, conditions };
}

/** The conditions of a course module as the API gives them. */
export interface Conditions {
  readonly show_when_unmet: boolean;
  readonly tree: Node;
}

/** Who may open a course module, as its editor writes it. */
export interface Access {
  /** The conditions as a list, or null for a tree too deep to show as one. */
  readonly listed: Listed | null;
  /** Whether those who may not open it yet see it listed. */
  readonly shown: boolean;
}

/** The access of a course module; one without conditions is always open. */
export function accessOf(conditions: Conditions | null): Access {
  return conditions ? { listed: listOf(conditions.tree), shown: conditions.show_when_unmet } : { listed: { combine: "all", conditions: [] }, shown: true };
}

/** What the API keeps of an access: nothing without conditions, and nothing to write for a tree the editor cannot show. */
export function conditionsOf(access: Access | null): Conditions | null | undefined {
  if (!access?.listed) return undefined;
  return access.listed.conditions.length ? { show_when_unmet: access.shown, tree: treeOf(access.listed) } : null;
}

/** The tree of a list. */
export function treeOf(listed: Listed): Node {
  return {
    operator: listed.combine,
    children: listed.conditions.map((c) => {
      const leaf: Node = { operator: "leaf", kind: c.kind, params: c.params };
      return c.negated ? { operator: "not", children: [leaf] } : leaf;
    }),
  };
}
