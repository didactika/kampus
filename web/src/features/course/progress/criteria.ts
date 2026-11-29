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

/** How a criterion of a course is told: what it requires, with the names of what it refers to. */

import type { Translate } from "../../../i18n/translator";
import type { CriterionBody, CriterionKind, Names } from "./types";

/** The icon of each kind of criterion. */
export const KIND_ICONS: Readonly<Record<CriterionKind, string>> = {
  activity: "task_alt",
  grade: "grading",
  date: "event",
  duration: "schedule",
  role_approval: "how_to_reg",
  course: "school",
};

/** What a criterion is told with: the texts, a day of the calendar and a number in the language of the page. */
export interface Telling {
  readonly t: Translate;
  readonly calendarDay: (iso: string) => string;
  readonly number: (value: string | number) => string;
}

/** What a criterion requires, told in a line. */
export function describe(criterion: CriterionBody, names: Names, { t, calendarDay, number }: Telling): string {
  switch (criterion.kind) {
    case "activity":
      return t(criterion.required === "passed" ? "tracking.criterion.activity.passed" : "tracking.criterion.activity.done", { name: names.modules[criterion.module] ?? t("tracking.unknown") });
    case "grade":
      return t("tracking.criterion.grade", { name: names.records[criterion.record] ?? t("tracking.unknown"), percent: number(criterion.min_percent) });
    case "date":
      return t("tracking.criterion.date", { date: calendarDay(criterion.on_or_after) });
    case "duration":
      return t("tracking.criterion.duration", { n: criterion.enrolled_days });
    case "role_approval":
      return t("tracking.criterion.role_approval", { role: names.roles[criterion.role] ?? t("tracking.unknown") });
    case "course":
      return t("tracking.criterion.course", { name: names.courses[criterion.course] ?? t("tracking.unknown") });
  }
}
