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

/** What the lists of what the installation does by itself are asked, in their address and to the API. */

import { listAddress, type PageAddress } from "../../lists/pages";

/** What the list of tasks is asked when nobody asks anything: every task. */
export const EVERY_TASK = { type: "", state: "" } as const;

/** What the list of tasks may be asked, by its parameter in the address. */
export type TasksAsked = Readonly<Record<keyof typeof EVERY_TASK, string>>;

/** `tasksAddress({ type: "", state: "failed" })(50)`: where the first page of the tasks is read. */
export function tasksAddress(asked: TasksAsked): PageAddress {
  return listAddress("/tasks/jobs", asked);
}

/** What the list of reactions is asked when nobody asks anything: those that failed. */
export const FAILED = { state: "dead" } as const;

/** The states of a reaction offered: those that failed, and those that wait. */
export const DELIVERY_STATES = ["dead", "pending"] as const;

/** What the list of reactions may be asked, by its parameter in the address. */
export type DeliveriesAsked = Readonly<Record<keyof typeof FAILED, string>>;

/** `deliveriesAddress({ state: "dead" })(50)`: where the first page of the reactions is read. */
export function deliveriesAddress(asked: DeliveriesAsked): PageAddress {
  return listAddress("/events/deliveries", asked);
}
