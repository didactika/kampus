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

import { describe, expect, it } from "vitest";

import { bandsProblem } from "../../src/features/course/grades/LettersEditor";
import { gradeText, scaleItems, type Showing } from "../../src/features/course/grades/show";

/** The texts a grade needs. */
const t = (key: string, values?: Readonly<Record<string, string | number>>) => (key === "grades.percent" ? `${values?.["value"]} %` : key);
const number = String;
const points: Showing = { scales: [{ id: "s", scope: "c", code: "level", name: "Level", version: 1, items: ["Poor", "Good", "Great"] }], letters: null, display: { kind: "points", decimals: 2 } };
const value = { grade_type: "value", scale: null, min: "0", max: "20" } as const;
const grade = (final: string | null, text: string | null = null) => ({ final, text });

describe("how a grade is told", () => {
  it("is nothing while there is no grade", () => {
    expect(gradeText(t, number, undefined, value, points)).toBeNull();
    expect(gradeText(t, number, grade(null), value, points)).toBeNull();
  });

  it("is told in points with the decimals of the course", () => {
    expect(gradeText(t, number, grade("12.345"), value, points)).toBe("12.35");
    expect(gradeText(t, number, grade("-1.005"), value, points)).toBe("-1.01");
    expect(gradeText(t, number, grade("12.50000"), value, { ...points, display: { kind: "points", decimals: 0 } })).toBe("13");
  });

  it("is told as the share of the range of its record", () => {
    const percentage: Showing = { ...points, display: { kind: "percentage", decimals: 1 } };
    expect(gradeText(t, number, grade("15"), value, percentage)).toBe("75 %");
    expect(gradeText(t, number, grade("5"), { ...value, min: "-10", max: "10" }, percentage)).toBe("75 %");
    expect(gradeText(t, number, grade("5"), { ...value, min: "5", max: "5" }, percentage)).toBe("5");
  });

  it("is told with the letter it reaches, and as a percentage where there are no letters", () => {
    const bands = [
      { letter: "A", min_percent: "90" },
      { letter: "B", min_percent: "50.5" },
      { letter: "C", min_percent: "0" },
    ];
    const letters: Showing = { ...points, letters: { id: "l", scope: "c", version: 1, bands }, display: { kind: "letter", decimals: 2 } };
    expect(gradeText(t, number, grade("18"), value, letters)).toBe("A");
    expect(gradeText(t, number, grade("10.1"), value, letters)).toBe("B");
    expect(gradeText(t, number, grade("10"), value, letters)).toBe("C");
    expect(gradeText(t, number, grade("10"), value, { ...letters, letters: null })).toBe("50 %");
  });

  it("is told with the item of its scale or its text, however the course shows numbers", () => {
    const scale = { grade_type: "scale", scale: "s", min: "1", max: "3" } as const;
    expect(gradeText(t, number, grade("2.00000"), scale, points)).toBe("Good");
    expect(gradeText(t, number, grade("9"), scale, points)).toBe("Great");
    expect(gradeText(t, number, grade("2"), { ...scale, scale: "gone" }, points)).toBe("2");
    expect(gradeText(t, number, grade(null, "Exempt"), { ...value, grade_type: "text" }, points)).toBe("Exempt");
    expect(scaleItems({ grade_type: "value", scale: null }, points)).toEqual([]);
  });
});

describe("the letters of a place", () => {
  it("can be saved when each starts from its own percentage and one from zero", () => {
    expect(bandsProblem([{ letter: "A", from: "50,5" }, { letter: "B", from: "0" }])).toBeNull();
  });

  it("says what is wrong otherwise", () => {
    expect(bandsProblem([])).toBe("grades.letters.problem.empty");
    expect(bandsProblem([{ letter: " ", from: "0" }])).toBe("grades.letters.problem.empty");
    expect(bandsProblem([{ letter: "A", from: "" }])).toBe("grades.letters.problem.percent");
    expect(bandsProblem([{ letter: "A", from: "120" }])).toBe("grades.letters.problem.percent");
    expect(bandsProblem([{ letter: "A", from: "0" }, { letter: "B", from: "0,0" }])).toBe("grades.letters.problem.repeated");
    expect(bandsProblem([{ letter: "A", from: "50" }])).toBe("grades.letters.problem.zero");
  });
});
