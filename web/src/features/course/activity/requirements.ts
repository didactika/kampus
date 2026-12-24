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
 * What a person must meet to open an activity, in words: each condition by its kind, with the names of what it refers
 * to in the course. A kind of a plugin is told by its own text, `<kind>.condition`, filled in with its parameters.
 */

import type { Requirement } from "../../../api/types";
import { textOr, type Translate, type Values } from "../../../i18n/translator";

/** The names of what conditions refer to, by id; one the person may not see has none. */
export interface Names {
  readonly modules: Readonly<Record<string, string>>;
  readonly groups: Readonly<Record<string, string>>;
  readonly records: Readonly<Record<string, string>>;
}

/** The parameters of a leaf. */
type Params = Readonly<Record<string, unknown>>;

/** The words of the parameters of a leaf, for a text with placeholders: only what can be written. */
const written = (params: Params): Values =>
  Object.fromEntries(Object.entries(params).filter((entry): entry is [string, string | number] => typeof entry[1] === "string" || typeof entry[1] === "number"));

/** The end of a range that is given, told by the text of each end; both when both are. */
function range(from: string | null, until: string | null): string {
  return [from, until].filter(Boolean).join(" ");
}

/** How each kind of the core is told. */
const KINDS: Readonly<Record<string, (t: Translate, params: Params, names: Names, date: (iso: string) => string) => string>> = {
  "activities.date": (t, { opens_at: opens, closes_at: closes }, _, date) =>
    range(opens ? t("activity.needs.from", { date: date(String(opens)) }) : null, closes ? t("activity.needs.until", { date: date(String(closes)) }) : null),
  "activities.group": (t, { group }, names) => {
    const name = names.groups[String(group)];
    return name ? t("activity.needs.group", { name }) : t("activity.needs.group.any");
  },
  "activities.profile": (t, { field, operator, value }) =>
    t("activity.needs.profile", {
      field: textOr(t, `conditions.profile.field.${String(field)}`, String(field)),
      operator: t(`conditions.profile.operator.${String(operator)}`),
      value: value === null || value === undefined ? "" : String(value),
    }).trim(),
  "progress.state": (t, { module, state }, names) => t(`activity.needs.state.${String(state)}`, { name: names.modules[String(module)] ?? t("activity.needs.other") }),
  "records.grade": (t, { record, min, max }, names) => {
    const name = names.records[String(record)] ?? t("activity.needs.grade");
    return range(min ? t("activity.needs.grade.min", { name, min: String(min) }) : null, max ? t("activity.needs.grade.max", { name, max: String(max) }) : null);
  },
};

/** `requirementText(t, leaf, names, date)`: a condition in words; one that can no longer hold says that it cannot. */
export function requirementText(t: Translate, leaf: Requirement, names: Names, date: (iso: string) => string): string {
  const kind = leaf.kind ?? "";
  if (!leaf.params) return t("activity.needs.broken");
  const params = leaf.params as Params;
  const words = KINDS[kind]?.(t, params, names, date);
  if (words) return words;
  const own = t(`${kind}.condition`, written(params));
  return own === `${kind}.condition` ? t("activity.needs.unknown") : own;
}
