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


/** The system groups as the client shows them: their kinds, their rules and the fields a rule compares. */

import type { Translate } from "../../../i18n/translator";

/** The profile fields a rule compares, in the order they are offered. */
export const RULE_FIELDS = ["given_name", "family_name", "language_code", "time_zone"] as const;

/** A rule: the people whose profile field equals a value. */
export interface GroupRule {
  readonly field: (typeof RULE_FIELDS)[number];
  readonly equals: string;
}

/** How the members of a group are chosen, as the server writes it. */
export type GroupKind = "Manual" | { readonly Rule: GroupRule };

/** A system group as the server lists it. */
export interface GroupView {
  readonly id: string;
  readonly scope: string;
  readonly code: string;
  readonly name: string;
  readonly kind: GroupKind;
  readonly members?: number;
}

/** The rule of a group, or null for one by hand. */
export function ruleOf(kind: GroupKind): GroupRule | null {
  return kind === "Manual" ? null : kind.Rule;
}

/** `ruleText(t, rule)`: the rule in words, such as "Language is es". */
export function ruleText(t: Translate, rule: GroupRule): string {
  return t("admin.groups.rule.text", { field: t(`admin.groups.field.${rule.field}`), value: rule.equals });
}
