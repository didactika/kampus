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

"use client";

/** The language and the time zone of the page for the components of the browser, chosen once by the server. */

import { createContext, use, useContext, useMemo, useSyncExternalStore, type ReactNode } from "react";

import { LOADERS } from "./generated/loaders";
import { deviceZone } from "./moments";
import { formatsOf, textOr, translatorOf, type Formats, type Texts, type Translate, type Words } from "./translator";

/** What a component needs to speak the language of the page. */
export interface I18n extends Formats {
  /** The language. */
  readonly language: string;
  /** The languages installed on the site the client speaks: the only ones offered to choose or to write in. */
  readonly languages: readonly string[];
  /** The time zone moments are told and written in: the one of the profile of the person, the one of the campus, or the one of their device. */
  readonly timeZone: string;
  /** Its messages. */
  readonly t: Translate;
  /** The message of a key that may have none, or a fallback. */
  readonly or: (key: string, fallback: string) => string;
}

const I18nContext = createContext<I18n | null>(null);

const loaded = new Map<string, Promise<Texts>>();

/** The texts of a language, loaded once; those of English for a language with none, and asked for again after a failure. */
function textsOf(language: string): Promise<Texts> {
  const known = loaded.get(language);
  if (known) return known;
  const load = LOADERS[language] ?? LOADERS["en"]!;
  const loading = load().catch((failure: unknown) => {
    loaded.delete(language);
    throw failure;
  });
  loaded.set(language, loading);
  return loading;
}

// The texts are asked for as soon as this runs, before the page needs them.
if (typeof document !== "undefined") void textsOf(document.documentElement.lang).catch(() => undefined);

/** The time zone of the device never changes while a page is open. */
const never = () => () => undefined;

/** The props of `I18nProvider`. */
export interface I18nProviderProps {
  readonly language: string;
  readonly languages: readonly string[];
  /** The time zone the person chose in their profile, or the one of the campus, when either chose one. */
  readonly timeZone: string | null;
  /** The words the campus, or the course of the page, uses in place of those of the texts. */
  readonly words: Words;
  /** The texts of the plugins the campus installed. */
  readonly more?: Texts;
  readonly children: ReactNode;
}

/**
 * Gives the language of the page to everything inside. The server cannot know the time zone of the device, so without
 * one in the profile the page is first told in UTC, the same in the server and in the browser, and at once in the time
 * of the device.
 */
export function I18nProvider({ language, languages, timeZone: chosen, words, more, children }: I18nProviderProps) {
  const texts = use(textsOf(language));
  const timeZone = useSyncExternalStore(
    never,
    () => chosen ?? deviceZone(),
    () => chosen ?? "UTC",
  );
  const value = useMemo<I18n>(() => {
    const t = translatorOf(language, texts, words, more);
    return { language, languages, timeZone, t, or: (key, fallback) => textOr(t, key, fallback), ...formatsOf(language, timeZone) };
  }, [language, languages, timeZone, texts, words, more]);
  return <I18nContext.Provider value={value}>{children}</I18nContext.Provider>;
}

/** The language of the page. */
export function useI18n(): I18n {
  const i18n = useContext(I18nContext);
  if (!i18n) throw new Error("useI18n needs an I18nProvider around it");
  return i18n;
}
