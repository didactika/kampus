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


/** What the pages of the progress of a course read: the report of its people, what completes it, and the tabs. */

/** The tabs of the progress of a course. */
export const PROGRESS_TABS = ["report", "criteria"] as const;

/** A tab of the progress of a course. */
export type ProgressTab = (typeof PROGRESS_TABS)[number];

/** The states of a person on a course module, in the order they are offered. */
export const STATES = ["not_started", "in_progress", "done", "done_passed", "done_failed"] as const;

/** The state of a person on a course module. */
export type StateCode = (typeof STATES)[number];

/** The state of a person on a course module, and whether a teacher decided it. */
export interface StateView {
  readonly course_module: string;
  readonly account: string;
  readonly state: StateCode;
  readonly source: "automatic" | "exception";
  readonly at: string;
  readonly version: number;
}

/** One thing a course requires, as it is written. */
export type CriterionBody =
  | { readonly kind: "activity"; readonly module: string; readonly required: "done" | "passed" }
  | { readonly kind: "grade"; readonly record: string; readonly min_percent: string }
  | { readonly kind: "date"; readonly on_or_after: string }
  | { readonly kind: "duration"; readonly enrolled_days: number }
  | { readonly kind: "role_approval"; readonly role: string }
  | { readonly kind: "course"; readonly course: string };

/** The kinds of criterion, in the order they are offered. */
export const CRITERION_KINDS = ["activity", "grade", "date", "duration", "role_approval", "course"] as const;

/** A kind of criterion. */
export type CriterionKind = (typeof CRITERION_KINDS)[number];

/** A criterion with whether a person meets it, or hidden when it rests on a grade the reader does not see. */
export type CriterionState = CriterionBody & { readonly id: string; readonly met: boolean; readonly hidden: boolean };

/** What completes a course. */
export interface CriteriaView {
  readonly aggregation: "all" | "any";
  readonly final: boolean;
  readonly criteria: readonly CriterionBody[];
}

/** A person of the progress report: where they stand in the course and in each course module. */
export interface ProgressRow {
  readonly account: string;
  readonly name: string;
  /** Whether they take part now. */
  readonly active: boolean;
  readonly state: "in_progress" | "completed" | "not_tracked";
  readonly completed_at: string | null;
  readonly criteria: readonly CriterionState[];
  readonly states: readonly StateView[];
}

/** A page of the progress report. */
export interface ProgressPage {
  readonly rows: readonly ProgressRow[];
  readonly next: string | null;
  readonly total: number;
}

/** A course module of the course, with the section it is in. */
export interface ModuleView {
  readonly id: string;
  readonly title: string;
  readonly section: string;
}

/** The names a criterion is described with: course modules, grade records, roles and courses by id. */
export interface Names {
  readonly modules: Readonly<Record<string, string>>;
  readonly records: Readonly<Record<string, string>>;
  readonly roles: Readonly<Record<string, string>>;
  readonly courses: Readonly<Record<string, string>>;
}

/** What the reader may do with progress in the course. */
export interface Abilities {
  readonly view_all: boolean;
  readonly decide: boolean;
  readonly manage: boolean;
  readonly mark: boolean;
  /** The criteria that ask for an approval the reader may give. */
  readonly approves: readonly string[];
}

/** The courses other courses require first, and those that require it. */
export interface PrerequisitesView {
  readonly requires: readonly string[];
  readonly required_by: readonly string[];
}
