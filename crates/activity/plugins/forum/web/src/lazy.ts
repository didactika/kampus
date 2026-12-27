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
// @package   kampus-activity-forum
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

"use client";

/** The parts of a forum that work in the browser, whose code comes only to the page that shows them. */

import dynamic from "next/dynamic";

/** `<Composer />`, with its own props. */
export const Composer = dynamic(() => import("./Composer").then((module) => module.Composer));

/** `<Conversation />`, with its own props. */
export const Conversation = dynamic(() => import("./Conversation").then((module) => module.Conversation));

/** `<DiscussionList />`, with its own props. */
export const DiscussionList = dynamic(() => import("./DiscussionList").then((module) => module.DiscussionList));

/** `<NoticesDialog />`, with its own props. */
export const NoticesDialog = dynamic(() => import("./NoticesDialog").then((module) => module.NoticesDialog));

/** `<VersionsDialog />`, with its own props. */
export const VersionsDialog = dynamic(() => import("./VersionsDialog").then((module) => module.VersionsDialog));
