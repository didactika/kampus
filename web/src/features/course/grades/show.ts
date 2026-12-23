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

/** How a grade is told, wherever it is shown: the item of its scale, its text, or its number as the course shows it. */

import type { Grade, Tree } from "../../../api/types";
import type { Translate } from "../../../i18n/translator";

/** What a course says about how its grades are shown: its scales, its letters and the way of showing them. */
export type Showing = Pick<Tree, "scales" | "letters" | "display">;

/** What tells the range of a grade. */
type Graded = Pick<Tree["records"][number], "grade_type" | "scale" | "min" | "max">;

/** The items of the scale of a record, from the lowest to the highest; none when it does not grade with one. */
export function scaleItems(record: Pick<Graded, "grade_type" | "scale">, showing: Pick<Showing, "scales">): readonly string[] {
  return record.grade_type === "scale" ? (showing.scales.find((scale) => scale.id === record.scale)?.items ?? []) : [];
}

/** The share of the range of its record a grade reaches, in percent; null for a record without a range. */
function percentOf(value: number, record: Graded): number | null {
  const [min, max] = [Number(record.min), Number(record.max)];
  return max > min ? ((value - min) / (max - min)) * 100 : null;
}

/** Rounds only to be shown, half away from zero, as the course sets its decimals. */
function rounded(value: number, decimals: number): number {
  const power = 10 ** decimals;
  return (Math.sign(value) * Math.round((Math.abs(value) + Number.EPSILON) * power)) / power;
}

/** `gradeText(t, number, grade, record, showing)`: the grade as the course shows it, or null when there is none yet. */
export function gradeText(t: Translate, number: (value: string | number) => string, grade: Pick<Grade, "final" | "text"> | undefined, record: Graded, showing: Showing): string | null {
  if (grade?.text) return grade.text;
  if (grade?.final === null || grade?.final === undefined) return null;
  const value = Number(grade.final);
  const items = scaleItems(record, showing);
  if (items.length) return items[Math.min(items.length, Math.max(1, Math.round(value))) - 1] ?? null;
  const { kind, decimals } = showing.display;
  const percent = kind === "points" ? null : percentOf(value, record);
  if (percent === null) return number(rounded(value, decimals));
  const letter = kind === "letter" ? showing.letters?.bands.find((band) => percent >= Number(band.min_percent))?.letter : undefined;
  return letter ?? t("grades.percent", { value: number(rounded(percent, decimals)) });
}

/** Whether a setting says how grades are shown. */
export function showsGrades(setting: { readonly key: string }): boolean {
  return setting.key === "records.display" || setting.key === "records.decimals";
}
