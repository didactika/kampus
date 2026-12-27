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
 * How a notification looks by its type: an icon and a colour role. A type no entry names takes the bell and the
 * primary colour; the module that declares a new type adds its look here with its texts.
 */

import { courseHref } from "../course/frame/tabs";

/** The look of a type. */
export interface Look {
  readonly icon: string;
  readonly tone: "primary" | "accent" | "success" | "info" | "warning";
}

/** The look of each type, by its code. */
const LOOKS: Readonly<Record<string, Look>> = {
  "notify.message_received": { icon: "mail", tone: "accent" },
  "records.grade_posted": { icon: "check_circle", tone: "success" },
  "progress.course_completed": { icon: "verified", tone: "success" },
  "reports.sent": { icon: "table_view", tone: "info" },
  "reports.not_sent": { icon: "table_view", tone: "warning" },
  "reports.stopped": { icon: "table_view", tone: "warning" },
  "progress.state_decided": { icon: "trending_up", tone: "info" },
  "activity_forum.announcement": { icon: "campaign", tone: "warning" },
  "activity_forum.discussion": { icon: "forum", tone: "accent" },
  "activity_forum.answer": { icon: "forum", tone: "accent" },
  "activity_forum.summary": { icon: "forum", tone: "info" },
  "activity_assignment.work_handed_in": { icon: "inbox", tone: "info" },
  "activity_assignment.work_returned": { icon: "undo", tone: "warning" },
  "activity_assignment.work_commented": { icon: "forum", tone: "info" },
  "activity_assignment.dates_given": { icon: "more_time", tone: "info" },
  "activity_assignment.due_soon": { icon: "schedule", tone: "warning" },
};

/** The look of a type of notification. */
export function lookOf(type: string): Look {
  return LOOKS[type] ?? { icon: "notifications", tone: "primary" };
}

/** What a notification carries about itself. */
type Payload = Readonly<Record<string, unknown>>;

/** A field of a payload, when it is a text with something in it. */
function text(payload: Payload, field: string): string | null {
  const value = payload[field];
  return typeof value === "string" && value !== "" ? value : null;
}

/** What a notification is about, by name: the graded item or the activity, and its course. */
export function aboutOf(payload: Payload): string {
  return [text(payload, "about"), text(payload, "course_name")].filter(Boolean).join(" · ");
}

/** What a notification asks of the page of its activity, such as the discussion and the message it tells of. */
function askedOf(payload: Payload): string {
  const asked = payload["asked"];
  if (!asked || typeof asked !== "object") return "";
  const said = Object.entries(asked).filter((one): one is [string, string] => typeof one[1] === "string");
  return said.length ? `?${new URLSearchParams(said)}` : "";
}

/** Where a notification leads: the report it tells of, in its course or in the campus; the activity it names, at what it tells of; the grades of its course, when it is of a record; or its course. None when it names none. */
export function placeOf(payload: Payload): string | null {
  const course = text(payload, "course");
  const report = text(payload, "report");
  if (report) return course ? `${courseHref(course, "reports")}/${report}` : `/admin/reports/${report}`;
  if (!course) return null;
  const module = text(payload, "module");
  if (module) return `/courses/${course}/activities/${module}${askedOf(payload)}`;
  return courseHref(course, text(payload, "record") ? "grades" : "");
}
