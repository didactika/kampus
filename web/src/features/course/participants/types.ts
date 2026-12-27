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


/** The participants of a course as their pages read them: enrolments with names, instances, requests, groups and sets. */

import type { Schema } from "@kampus/sdk";

import { listAddress, type PageAddress } from "../../lists/pages";

/** An enrolment with the name its person shows. */
export interface ParticipantView {
  readonly id: string;
  readonly account: string;
  readonly name: string;
  readonly instance: string;
  readonly status: "active" | "suspended";
  readonly starts_at: string;
  readonly ends_at: string | null;
  readonly version: number;
}

/** What may happen to an enrolment when its time ends, in the order it is offered. */
export const EXPIRY_ACTIONS = ["suspend", "keep_without_role", "remove"] as const;

/** What happens to an enrolment when its time ends. */
export type ExpiryAction = (typeof EXPIRY_ACTIONS)[number];

/** A way into the course. */
export interface InstanceView {
  readonly id: string;
  readonly name: string;
  readonly method: "manual" | "self" | "system_group" | "guest";
  readonly role: string;
  readonly enabled: boolean;
  readonly capacity: number | null;
  readonly requires_approval: boolean;
  readonly has_key: boolean;
  readonly open_from: string | null;
  readonly open_until: string | null;
  readonly default_days: number | null;
  readonly expiry_action: ExpiryAction;
  readonly source: string | null;
  /** How many enrolments came in by it. */
  readonly enrolments: number;
  readonly version: number;
}

/** A page of the participants of a course. */
export interface PeoplePage {
  readonly items: readonly ParticipantView[];
  readonly next: string | null;
  /** How many enrolments the search finds. */
  readonly total: number;
  /** How many people the course has, whatever is searched. */
  readonly people: number;
}

/** What the list of participants shows when nobody asks anything. */
export const EVERYONE = { q: "", status: "all" } as const;

/** Where the pages of the participants of a course are read. */
export function peopleAddress(course: string, { q, status }: Readonly<Record<keyof typeof EVERYONE, string>>): PageAddress {
  return listAddress(`/enrol/courses/${course}/people`, { search: q, status: status === EVERYONE.status ? undefined : status });
}

/** Each person once, however many enrolments they have. */
export function once(items: readonly ParticipantView[]): ParticipantView[] {
  return [...new Map(items.map((item) => [item.account, item])).values()];
}

/** A request to join the course. */
export interface RequestView {
  readonly id: string;
  readonly account: string;
  readonly instance: string;
  readonly message: string | null;
  readonly created_at: string;
  /** The name the person shows. */
  readonly name: string;
}

/** Who may see a group, as it is offered: the first is what a new one has. */
export const GROUP_VISIBILITIES = ["everyone", "members", "own_only", "nobody"] as const satisfies readonly Schema<"GroupVisibility">[];

/** A group of the course with its members. */
export interface GroupView extends Readonly<Schema<"Group">> {
  readonly members: readonly { readonly account: string; readonly name: string; readonly origin: Schema<"MemberOrigin"> }[];
}

/** A set of groups of the course. */
export interface GroupSetView {
  readonly id: string;
  readonly name: string;
  readonly code: string | null;
  readonly groups: readonly string[];
}

/** A role a course may give. */
export interface RoleChoice {
  readonly id: string;
  readonly name: string;
}

/** The tabs of the page of participants. */
export const PARTICIPANT_TABS = ["people", "methods", "requests", "groups"] as const;

/** A tab of the page of participants. */
export type ParticipantTab = (typeof PARTICIPANT_TABS)[number];
