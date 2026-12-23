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

/** The words a campus uses for what its modules name: course, section, or whatever it renamed them to. */

import { textOr, type Translate } from "../../i18n/translator";

/** A term as the API answers it. */
export interface TermView {
  readonly code: string;
  readonly singular: string;
  readonly plural: string;
}

/** The word for one and for several. */
export interface TermForms {
  readonly singular: string;
  readonly plural: string;
}

/** `term("courses.course").plural`: the word of the scope for a term. */
export type Terms = (code: string) => TermForms;

/** The address of the words of a scope in a language. */
export const termsAddress = (scope: string, language: string) => `/customise/scopes/${scope}/terms?language=${encodeURIComponent(language)}`;

/** The words read; for a term that was not, the name its module gives it, or its code. */
export function termsOf(t: Translate, read: readonly TermView[]): Terms {
  const known = new Map(read.map((term) => [term.code, term]));
  return (code) => {
    const found = known.get(code);
    if (found) return { singular: found.singular, plural: found.plural };
    const name = textOr(t, `${code}.term`, code);
    return { singular: name, plural: name };
  };
}
