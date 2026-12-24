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
 * Every language the client has texts for, on the server: which a site speaks, how much of the client each translates,
 * and the messages of any of them. It holds the texts of every language, so the browser never loads it: a component
 * takes its messages from `useI18n`.
 */

import { BUNDLES } from "./generated/bundles";
import { translatorOf, type Texts, type Translate, type Words } from "./translator";

/**
 * The languages the client has texts for: every language with a file in a strings folder. A site speaks only those of
 * them it has installed (see `spokenOf`).
 */
export const AVAILABLE: readonly string[] = Object.keys(BUNDLES);

/** The languages a site speaks: those installed on it that the client has texts for; English when it has none of them. */
export function spokenOf(installed: readonly string[]): readonly string[] {
  const spoken = AVAILABLE.filter((language) => installed.includes(language));
  return spoken.length ? spoken : ["en"];
}

/** How much of the client a language translates, from 0 to 1: its own texts against all of them. */
export function completenessOf(language: string): number {
  const bundle = BUNDLES[language];
  if (!bundle) return 0;
  const all = Object.keys(bundle.texts).length;
  return all ? (all - bundle.missing.length) / all : 0;
}

/**
 * `matching("es-MX", ["en", "es"])`: the language spoken that answers one asked for: itself, its main language, or a
 * regional form of it, in that order.
 */
export function matching(asked: string, spoken: readonly string[]): string | undefined {
  const wanted = asked.toLowerCase();
  const main = wanted.split("-")[0] ?? "";
  return (
    spoken.find((language) => language.toLowerCase() === wanted) ??
    spoken.find((language) => language.toLowerCase() === main) ??
    spoken.find((language) => language.toLowerCase().split("-")[0] === main)
  );
}

/**
 * The language of a request from its `Accept-Language`: the first asked for that is spoken, the fallback otherwise (or
 * the first spoken when the fallback is not).
 */
export function languageOf(acceptLanguage: string | null | undefined, spoken: readonly string[] = AVAILABLE, fallback = "en"): string {
  const asked = (acceptLanguage ?? "")
    .split(",")
    .map((part) => part.split(";")[0]!.trim())
    .filter(Boolean);
  for (const one of asked) {
    const found = matching(one, spoken);
    if (found) return found;
  }
  return spoken.includes(fallback) ? fallback : (spoken[0] ?? "en");
}

/** `gendersOf("es")`: the genders of the words of a language that others agree with, by its `grammar.*` texts; none in English. */
export function gendersOf(language: string): readonly string[] {
  const keys = Object.keys(BUNDLES[language]?.texts ?? {}).filter((key) => key.startsWith("grammar."));
  const others = ["feminine", "neuter"].filter((gender) => keys.some((key) => key.split(".").includes(gender)));
  return others.length ? ["masculine", ...others] : [];
}

const translators = new Map<string, Translate>();

/** The messages of a language, with the words of a campus where it has its own and the texts of its plugins; those of English for a language the client has no texts for. */
export function translator(language: string, words: Words = {}, more: Texts = {}): Translate {
  const own = Object.keys(words).length > 0 || Object.keys(more).length > 0;
  const known = own ? undefined : translators.get(language);
  if (known) return known;
  const made = translatorOf(language, (BUNDLES[language] ?? BUNDLES["en"])?.texts ?? {}, words, more);
  if (!own) translators.set(language, made);
  return made;
}
