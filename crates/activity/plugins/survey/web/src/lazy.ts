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
// @package   kampus-activity-survey
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

"use client";

/** The parts of a survey that work in the browser, whose code comes only to the page that shows them. */

import dynamic from "next/dynamic";

/** `<Form />`, with its own props. */
export const Form = dynamic(() => import("./Form").then((module) => module.Form));

/** `<People />`, with its own props. */
export const People = dynamic(() => import("./People").then((module) => module.People));

/** `<Questions />`, with its own props. */
export const Questions = dynamic(() => import("./Questions").then((module) => module.Questions));

/** `<ResponseList />`, with its own props. */
export const ResponseList = dynamic(() => import("./ResponseList").then((module) => module.ResponseList));

/** `<Results />`, with its own props. */
export const Results = dynamic(() => import("./Results").then((module) => module.Results));

/** `<TooFew />`, with its own props. */
export const TooFew = dynamic(() => import("./TooFew").then((module) => module.TooFew));
