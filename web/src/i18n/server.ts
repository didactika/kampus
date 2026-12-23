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
 * installed on the site are spoken: the one of the profile of the person first, then the one of the browser, then the
 * default one of the campus. Moments are told in the time zone of the profile, in UTC without one; a component that
 * tells a moment to the person does it in the browser, which knows the time of their device.
 */

import { headers } from "next/headers";
import { cache } from "react";

import { optional } from "../api/server";
import type { Profile } from "../api/types";

import { languageOf, matching, spokenOf, translator } from "./bundles";
import { directionOf, formatsOf, textOr } from "./translator";

/** The profile of the person of the request; none when nobody is signed in. */
const profile = () => optional<Profile | null>("/users/me/profile", null);

/** The languages installed on the site and the default one of the campus. */
const site = () => optional<{ readonly installed: readonly string[]; readonly default: string }>("/customise/languages", { installed: ["en"], default: "en" });

/** Whether this server knows a time zone. */
function known(timeZone: string): boolean {
  try {
    new Intl.DateTimeFormat("en", { timeZone });
    return true;
  } catch {
    return false;
  }
}

/** The language of the request, the languages it may be spoken in, its direction, its time zone and its messages. */
export const requestI18n = cache(async () => {
  const [person, campus, asked] = await Promise.all([profile(), site(), headers()]);
  const languages = spokenOf(campus.installed);
  const own = person?.language_code ? matching(person.language_code, languages) : undefined;
  const language = own ?? languageOf(asked.get("accept-language"), languages, campus.default);
  const t = translator(language);
  const timeZone = person?.time_zone && known(person.time_zone) ? person.time_zone : null;
  return { language, languages, timeZone, direction: directionOf(language), t, or: (key: string, fallback: string) => textOr(t, key, fallback), ...formatsOf(language, timeZone ?? "UTC") };
});
