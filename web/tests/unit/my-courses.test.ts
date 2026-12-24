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

/** What the client asks of the courses of a person, and how it puts together their page. */

import { describe, expect, it, vi } from "vitest";

import { type MyCourse, myCoursesAddress, readMyCourses, readMyGrades, USUALLY, viewOf } from "../../src/features/courses/my-courses";

const COUNTS = { all: 3, in_progress: 2, future: 1, past: 0, starred: 1, put_away: 0 };

/** A course of a person, as far as the page looks at it. */
const course = (id: string) => ({ course: { id } }) as MyCourse;

/** An API that answers by the path asked, and what it was asked. */
function answering(answers: Readonly<Record<string, unknown>>) {
  const asked: string[] = [];
  const api = <T>(address: string): Promise<T> => {
    asked.push(address);
    const answer = answers[address.split("?")[0]!];
    return answer === undefined ? Promise.reject(new Error("no answer")) : Promise.resolve(answer as T);
  };
  return { api, asked };
}

describe("the courses of a person", () => {
  it("are asked for by what is searched, the view, the order and the language, the usual ones when a word is unknown", () => {
    const address = myCoursesAddress("c1", { ...USUALLY, q: " physics ", view: "starred", sort: "newest" }, "es");
    expect(address(50, "x")).toBe("/courses/campuses/c1/my-courses?q=physics&view=starred&sort=newest&locale=es&limit=50&after=x");
    expect(myCoursesAddress("c1", { q: "", view: "other", sort: "other" }, "en")(25)).toBe("/courses/campuses/c1/my-courses?view=all&sort=name&locale=en&limit=25");
    expect([viewOf("past"), viewOf("other"), viewOf(null)]).toEqual(["past", "all", "all"]);
  });

  it("come with how far the person has gone in each, and with how many the view has", async () => {
    const { api } = answering({
      "/courses/campuses/c1/my-courses": { items: [course("a"), course("b")], next: "n", counts: COUNTS },
      "/progress/my-courses": [{ course: "a", done: 1, total: 4, completed: false }],
    });
    const page = await readMyCourses("/courses/campuses/c1/my-courses?view=in_progress&limit=50", api);
    expect([page.total, page.next, page.items.length]).toEqual([2, "n", 2]);
    expect(page.advances).toEqual({ a: { course: "a", done: 1, total: 4, completed: false } });
  });

  it("ask about a few courses at a time, so no address is too long", async () => {
    const items = Array.from({ length: 120 }, (_, n) => course(`c${n}`));
    const { api, asked } = answering({ "/courses/campuses/c1/my-courses": { items, counts: COUNTS }, "/progress/my-courses": [] });
    await readMyCourses("/courses/campuses/c1/my-courses?limit=200", api);
    expect(asked.slice(1).map((address) => address.split("course=").length - 1)).toEqual([50, 50, 20]);
  });

  it("are shown without their progress when it cannot be read, while the page of the grades says so", async () => {
    const { api } = answering({ "/courses/campuses/c1/my-courses": { items: [course("a")], counts: COUNTS } });
    expect((await readMyCourses("/courses/campuses/c1/my-courses?view=all", api)).advances).toEqual({});
    await expect(readMyGrades("/courses/campuses/c1/my-courses?view=all", api)).rejects.toThrow("no answer");
  });

  it("ask nothing about no courses", async () => {
    const api = vi.fn().mockResolvedValue({ items: [], counts: { ...COUNTS, all: 0 } });
    expect((await readMyGrades("/courses/campuses/c1/my-courses?view=all", api)).total).toBe(0);
    expect(api).toHaveBeenCalledTimes(1);
  });
});
