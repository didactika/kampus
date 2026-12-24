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
// @package   web/sdk
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------


/**
 * The client of the API of Kampus for the web client and its UI modules: the types of every route and schema,
 * generated from the document the server serves, so the client never guesses the shape of an answer.
 */

import type { components, paths } from "./schema.generated";

export type { components, paths };

/** A schema of the API, by its name. */
export type Schema<Name extends keyof components["schemas"]> = components["schemas"][Name];

/** What an operation answers when it goes well, by its path and its method: `Answer<"/courses/categories/{id}/courses">`. */
export type Answer<Path extends keyof paths, Method extends keyof paths[Path] = "get" & keyof paths[Path]> = paths[Path][Method] extends { readonly responses: { readonly 200: { readonly content: { readonly "application/json": infer Body } } } } ? Body : never;
