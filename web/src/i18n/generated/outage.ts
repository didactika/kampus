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

/** The texts of the page shown when nothing else can be, in every language, since it can load none. Written by `scripts/collect-strings.ts`; do not edit. */

import type { Texts } from "../translator";

/** The texts of `error.unavailable` and of trying again, by language. */
export const OUTAGE: Readonly<Record<string, Texts>> = {
  "en": {
    "error.unavailable": "The campus is not available",
    "error.unavailable.lead": "The campus cannot be shown at this moment. Please try again in a few minutes.",
    "error.retry": "Try again"
  },
  "es": {
    "error.unavailable": "El campus no está disponible",
    "error.unavailable.lead": "No es posible mostrar el campus en este momento. Inténtelo de nuevo dentro de unos minutos.",
    "error.retry": "Reintentar"
  }
};
