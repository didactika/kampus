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
 * What a person reads when something fails: the words of the place for the failures it expects, and otherwise what
 * happened as far as it can be told, so nobody reads "an error has occurred" when the connection was lost, somebody
 * else changed the same thing or they may not do it.
 */

import { textOr, type Translate } from "../i18n/translator";
import { ApiError } from "./problem";

/** The words of a place for the failures it expects, by the code of the problem or by its status, such as `"409"`. */
export type Words = Readonly<Record<string, string>>;

/** A change the person gave up themselves, such as closing the dialog that asked for their password: nothing is said. */
export class Cancelled extends Error {
  constructor() {
    super("cancelled");
    this.name = "Cancelled";
  }
}

/** The failures told the same everywhere, by the code of the problem. */
const KNOWN: Readonly<Record<string, string>> = {
  "customise.feature_off": "error.feature_off",
  "identity.second_factor_demanded": "error.second_factor",
  "access.view_as_read_only": "error.viewing",
};

/** The failures told the same everywhere, by status. */
const COMMON: Readonly<Record<number, string>> = {
  0: "error.unreachable",
  401: "error.session",
  403: "error.forbidden",
  412: "error.conflict",
  429: "error.throttled",
  502: "error.unreachable",
  503: "error.unreachable",
};

/** What the plugin or the module that refused something says of it: `activity_choice.option_chosen` is `activity_choice.refused.option_chosen`. */
const refusal = (t: Translate, failure: ApiError): string => textOr(t, failure.code.replace(".", ".refused."), "");

/**
 * `explain(t, failure, { "409": t("…") }, t("…"))`: the message of a failure: the words of the place for its code or
 * its status, then the one its code has everywhere or whoever refused it gives, then the one of its status, then `otherwise`, or the general one. Nothing for a change given
 * up.
 */
export function explain(t: Translate, failure: unknown, words: Words = {}, otherwise?: string): string | null {
  if (failure instanceof Cancelled) return null;
  if (failure instanceof ApiError) {
    const known = KNOWN[failure.code];
    const own = words[failure.code] ?? (known ? t(known) : words[String(failure.status)]);
    const said = own || refusal(t, failure);
    if (said) return said;
    const common = COMMON[failure.status];
    if (common) return t(common);
  }
  return otherwise ?? t("error.generic");
}

/** `fieldProblems(t, failure)`: what is wrong with each field the API names, by field; the rules of one field together. */
export function fieldProblems(t: Translate, failure: unknown): Readonly<Record<string, string>> {
  if (!(failure instanceof ApiError)) return {};
  const problems: Record<string, string> = {};
  const otherwise = refusal(t, failure) || t("field.rule.other");
  for (const { field, rule } of failure.fields) {
    const text = textOr(t, `field.rule.${rule}`, otherwise);
    if (!problems[field]) problems[field] = text;
    else if (!problems[field].includes(text)) problems[field] += ` ${text}`;
  }
  return problems;
}
