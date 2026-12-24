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
// @package   kampus-activity-assignment
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

"use client";

/** The parts of an assignment that run in the browser, each loaded when it is shown: the page of another type loads none. */

import { later } from "@kampus/web/host/client";

/** See `GivenGrade.tsx`. */
export const GivenGrade = later(() => import("./GivenGrade").then((part) => part.GivenGrade));
/** See `HowTheyStand.tsx`. */
export const HowTheyStand = later(() => import("./HowTheyStand").then((part) => part.HowTheyStand));
/** See `MyWork.tsx`. */
export const MyWork = later(() => import("./MyWork").then((part) => part.MyWork));
/** See `Review.tsx`. */
export const Review = later(() => import("./Review").then((part) => part.Review));
/** See `Submissions.tsx`. */
export const Submissions = later(() => import("./Submissions").then((part) => part.Submissions));
/** See `WhereYouStand.tsx`. */
export const WhereYouStand = later(() => import("./WhereYouStand").then((part) => part.WhereYouStand));
