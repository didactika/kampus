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
 * The language of the request a server component renders, and its messages and formatters. Only the languages
 * installed on the site are spoken: in the pages of a course the one the course is given in, if it is given in one; then
 * the one of the profile of the person, then the one of the browser, then the default one of the campus. What the
 * campus renamed, such as its courses, is told with its words: those of the course in its pages, and those of the campus
 * elsewhere. Moments are told in the time zone of the profile, without one in the one of the campus, and in UTC when
 * nobody chose any; a component that tells a moment to the
 * person does it in the browser, which knows the time of their device.
 */

import { headers } from "next/headers";
import { cache } from "react";

import { optional } from "../api/server";
import type { CourseWithOwners, Me, Profile, Term } from "../api/types";

import { namesOf, NO_NAMES } from "../features/plugins/names";

import { languageOf, matching, spokenOf, translator } from "./bundles";
import { PAGE_PATH } from "./page-path";
import { directionOf, formatsOf, textOr, type Words } from "./translator";

/** The profile of the person of the request; none when nobody is signed in. */
const profile = () => optional<Profile | null>("/users/me/profile", null);

/** The languages installed on the site, the default one of the campus and its time zone, when it chose one. */
const site = () => optional<{ readonly installed: readonly string[]; readonly default: string; readonly time_zone: string | null }>("/customise/languages", { installed: ["en"], default: "en", time_zone: null });

/** The course whose page is asked for, when the person sees it. */
async function courseAsked(): Promise<CourseWithOwners | null> {
  const id = /^\/courses\/([\da-f-]{36})(?:\/|$)/i.exec((await headers()).get(PAGE_PATH) ?? "")?.[1];
  return id ? optional<CourseWithOwners | null>(`/courses/courses/${id}`, null) : null;
}

/** The words a scope has of its own in a language; the others are those of the texts. */
async function wordsOf(scope: string | undefined, language: string): Promise<Words> {
  const terms = scope ? await optional<readonly Term[]>(`/customise/scopes/${scope}/terms?language=${language}`, []) : [];
  return Object.fromEntries(terms.filter((term) => term.origin.from !== "declared").map(({ code, singular, plural, gender }) => [code, { singular, plural, gender: gender ?? null }]));
}

/** Whether this server knows a time zone. */
function known(timeZone: string): boolean {
  try {
    new Intl.DateTimeFormat("en", { timeZone });
    return true;
  } catch {
    return false;
  }
}

/** The languages, the formats and the messages of a request, in a course or outside every course. */
async function i18nOf(course: CourseWithOwners | null) {
  const [person, campus, account, asked] = await Promise.all([profile(), site(), optional<Me | null>("/identity/me", null), headers()]);
  const languages = spokenOf(campus.installed);
  const spoken = (language: string | null | undefined) => (language ? matching(language, languages) : undefined);
  const language = spoken(course?.language_code) ?? spoken(person?.language_code) ?? languageOf(asked.get("accept-language"), languages, campus.default);
  const [words, plugins] = await Promise.all([wordsOf(course?.scope ?? account?.campus, language), account ? namesOf(language) : NO_NAMES]);
  const t = translator(language, words, plugins.texts);
  const timeZone = [person?.time_zone, campus.time_zone].find((zone) => zone && known(zone)) ?? null;
  return { language, languages, words, plugins, timeZone, direction: directionOf(language), t, or: (key: string, fallback: string) => textOr(t, key, fallback), ...formatsOf(language, timeZone ?? "UTC") };
}

/** The language of the page asked for, the languages it may be spoken in, its direction, its time zone and its messages. */
export const requestI18n = cache(async () => i18nOf(await courseAsked()));

/** The same for what is around every page, such as the main bar, which speaks to the person whatever the course is in. */
export const frameI18n = cache(async () => i18nOf(null));
