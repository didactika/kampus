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
/** What the pages of an assignment tell of some work, and what keeps it from being handed in. */

import { describe, expect, it } from "vitest";

import { datesIn, EVERYBODY, isOf, lackOf, ofListAddress, ownOnes, ownStanding, type Rules, standingOf, submissionsHref, timeLeft, wordsIn } from "../../../crates/activity/plugins/assignment/web/src/assignment";
import { gradeOf, partsOf } from "../../../crates/activity/plugins/assignment/web/src/grades";

/** What an assignment asks for: a text of three words at most and two files. */
const RULES: Rules = { text: true, max_words: 3, max_files: 2, max_file_size: 1024, file_kinds: ["pdf"], drafts: true, asks_declaration: true, declaration: null, max_grade: "10", pass_grade: null };

/** Work in a state. */
const work = (state: "draft" | "submitted" | "returned", late = false) => ({ state, late, text: null, words: 0, files: [], declared: false, handed_in_at: null, changed_at: "2027-01-10T10:00:00Z", returned_note: null });

describe("where some work stands", () => {
  it("is told to its author by what they may still do", () => {
    const grade = { value: "8", feedback: null, files: [], graded_at: "2027-01-12T10:00:00Z" };
    expect(ownStanding({ work: null, closed: null, grade: null })).toBe("none");
    expect(ownStanding({ work: null, closed: "ended", grade: null })).toBe("missing");
    expect(ownStanding({ work: work("draft"), closed: null, grade: null })).toBe("draft");
    expect(ownStanding({ work: work("draft"), closed: "ended", grade: null })).toBe("missing");
    expect(ownStanding({ work: work("submitted", true), closed: "handed_in", grade: null })).toBe("late");
    expect(ownStanding({ work: work("submitted"), closed: "graded", grade })).toBe("graded");
    expect(ownStanding({ work: work("returned"), closed: null, grade }), "given back after its grade, it is to be done again").toBe("returned");
  });

  it("is told to who grades by what they have to do", () => {
    expect(standingOf({ state: "submitted", to_grade: true, graded_at: "2027-01-12T10:00:00Z" }), "handed in again").toBe("to_grade");
    expect(standingOf({ state: "submitted", to_grade: false, graded_at: "2027-01-12T10:00:00Z" })).toBe("graded");
    expect(standingOf({ state: null, to_grade: false })).toBe("none");
  });
});

describe("the time left", () => {
  const now = new Date("2027-01-10T10:00:00Z").getTime();
  it.each([
    ["2027-01-10T10:00:20Z", { unit: "minutes", n: 1 }],
    ["2027-01-10T10:45:00Z", { unit: "minutes", n: 45 }],
    ["2027-01-11T22:30:00Z", { unit: "hours", n: 36 }],
    ["2027-01-13T09:00:00Z", { unit: "days", n: 2 }],
    ["2027-01-10T09:59:00Z", null],
  ])("until %s is %o", (until, left) => expect(timeLeft(until, now)).toEqual(left));
});

describe("what is handed in", () => {
  const written = (text: string, more: object = {}) => ({ text, files: [], declared: true, ...more });

  it("is counted as it reads", () => {
    expect(wordsIn("<p>Two <strong>wo</strong>rds</p><p>more&nbsp;here</p>")).toBe(4);
    expect(wordsIn("<p></p>")).toBe(0);
  });

  it("is of the kinds asked for, whatever the case of its name", () => {
    expect(["Report.PDF", "report.docx", "report"].map((name) => isOf(name, ["pdf"]))).toEqual([true, false, false]);
    expect(isOf("report", [])).toBe(true);
  });

  it("says the first thing it lacks", () => {
    expect(lackOf(RULES, written("<p>One</p>"), 1)).toBe("sending");
    expect(lackOf(RULES, written("<p> </p>"), 0)).toBe("empty");
    expect(lackOf(RULES, written("<p>One two three four</p>"), 0)).toBe("words");
    expect(lackOf(RULES, written("", { files: [1, 2, 3] }), 0)).toBe("files");
    expect(lackOf(RULES, written("<p>One</p>", { declared: false }), 0)).toBe("declaration");
    expect(lackOf(RULES, written("<p>One</p>"), 0)).toBeNull();
  });
});

describe("the grades of several people", () => {
  it("are read with a point or a comma, and only between 0 and the highest", () => {
    expect(["7.5", " 7,5 ", "7,", ",5", "0", "10", ""].map((text) => gradeOf(text, "10")?.value)).toEqual(["7.5", "7.5", "7", "0.5", "0", "10", null]);
    for (const text of ["11", "-1", "1e1", "seven", "1.2.3", "."]) expect(gradeOf(text, "10"), text).toBeNull();
  });

  it("are sent in parts", () => {
    expect(partsOf([1, 2, 3, 4, 5], 2)).toEqual([[1, 2], [3, 4], [5]]);
    expect(partsOf([], 2)).toEqual([]);
  });
});

describe("the dates of one person", () => {
  const dates = datesIn({ due_at: "2027-01-10T10:00:00Z", cutoff_at: "", closes_at: 3 });

  it("are read from the settings of the assignment, none where there is none", () => {
    expect(dates).toEqual({ due_at: "2027-01-10T10:00:00Z", cutoff_at: null });
  });

  it("are kept as theirs only when they are not those of the assignment", () => {
    expect(ownOnes({ due_at: "2027-01-10T10:00:00.000Z", cutoff_at: null }, dates)).toEqual({ due_at: null, cutoff_at: null });
    expect(ownOnes({ due_at: null, cutoff_at: "2027-02-01T10:00:00Z" }, dates)).toEqual({ due_at: null, cutoff_at: "2027-02-01T10:00:00Z" });
  });
});

describe("the address of some work", () => {
  it("keeps what was asked of the list, and leaves out what is usual", () => {
    expect(submissionsHref("/list")).toBe("/list");
    expect(submissionsHref("/list", { ...EVERYBODY, q: "ada" }, "k1")).toBe("/list?q=ada&person=k1");
    expect(ofListAddress("m1", "k1/around", { ...EVERYBODY, show: "to_grade", order: "handed_in" })).toBe("/activity_assignment/assignments/m1/submissions/k1/around?standing=to_grade&order=handed_in");
    expect(ofListAddress("m1", "k1/around", EVERYBODY)).toBe("/activity_assignment/assignments/m1/submissions/k1/around");
  });
});
