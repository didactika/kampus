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

/**
 * What shows when the document itself fails, such as when the API cannot be reached for the theme or the language: with
 * no language, theme or texts to count on, a plain page in the language of the browser, and a way to try again.
 */

import { useSyncExternalStore } from "react";

import { OUTAGE } from "../i18n/generated/outage";

/** The language of the browser never changes while the page is open. */
const never = () => () => undefined;

/** The document that failed. */
export default function GlobalError() {
  const asked = useSyncExternalStore(never, () => navigator.language, () => "en");
  const language = [asked, asked.split("-")[0] ?? ""].find((code) => code in OUTAGE) ?? "en";
  const texts = OUTAGE[language] ?? {};
  const title = texts["error.unavailable"];
  return (
    <html lang={language}>
      <body style={{ margin: 0, minHeight: "100dvh", display: "grid", placeItems: "center", fontFamily: "system-ui, sans-serif", colorScheme: "light dark" }}>
        <title>{title}</title>
        <main role="alert" style={{ maxWidth: 480, padding: 24, textAlign: "center" }}>
          <h1 style={{ fontSize: "1.75rem" }}>{title}</h1>
          <p>{texts["error.unavailable.lead"]}</p>
          <button type="button" onClick={() => window.location.reload()} style={{ font: "inherit", padding: "0.5rem 1.25rem" }}>
            {texts["error.retry"]}
          </button>
        </main>
      </body>
    </html>
  );
}
