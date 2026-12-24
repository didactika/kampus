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

/** A list of the server shown a page at a time, and what the lists of the people of a course ask. */

import { act } from "react";
import { beforeEach, describe, expect, it, vi } from "vitest";

import { FOLLOWED, GRADED, gradesAddress, progressAddress } from "../../src/features/course/reports";
import { EVERYONE, once, peopleAddress, type ParticipantView } from "../../src/features/course/participants/types";
import { coursesAddress } from "../../src/features/admin/courses/courses-address";
import { askedOf } from "../../src/features/lists/address";
import { lengthOf, listAddress, type PageAddress } from "../../src/features/lists/pages";
import { type PagedRead, type Served, usePagedRead } from "../../src/features/lists/usePagedRead";
import { running } from "./support/render";

const read = vi.hoisted(() => vi.fn());

vi.mock("../../src/api/browser", () => ({ browserApi: read }));
vi.mock("../../src/i18n/I18nProvider", () => ({ useI18n: () => ({ t: (key: string) => key }) }));

interface Numbers {
  readonly rows: readonly number[];
  readonly next: string | null;
  readonly total: number;
}

/** What is given to the list: where it is read and the page that came with the page of the client. */
interface Given {
  readonly address: PageAddress;
  readonly served: Served<Numbers>;
}

/** A server with a list of numbers, read by the position of the next one. */
function server(total: () => number) {
  return async (address: string): Promise<Numbers> => {
    const params = new URL(address, "http://example.org").searchParams;
    const from = Number(params.get("after") ?? 0);
    const to = Math.min(total(), from + Number(params.get("limit")));
    return { rows: Array.from({ length: Math.max(0, to - from) }, (_, i) => from + i), next: to < total() ? String(to) : null, total: total() };
  };
}

/** The pager as the list draws it. */
const pagerOf = (list: PagedRead<Numbers>) => (list.pager as { readonly props: { readonly page: number; readonly size: number; readonly onPage: (page: number) => void; readonly onSize: (size: number) => void } } | null)?.props;

describe("a list read a page at a time", () => {
  let total = 120;
  const address = listAddress("/numbers", {});
  const start = async () => {
    const answers = server(() => total);
    read.mockImplementation(answers);
    const served = { address: address(50), page: await answers(address(50)) };
    return { served, list: await running<Given, PagedRead<Numbers>>((given) => usePagedRead(given.address, given.served), { address, served }) };
  };

  beforeEach(() => {
    total = 120;
    read.mockReset();
    document.body.replaceChildren();
  });

  it("asks the server for nothing until another page is wanted", async () => {
    const { list } = await start();
    expect(list.now().page.rows).toHaveLength(50);
    expect(read).not.toHaveBeenCalled();
    await act(async () => pagerOf(list.now())!.onPage(1));
    await act(async () => pagerOf(list.now())!.onPage(2));
    expect(list.now().page.rows).toEqual(Array.from({ length: 20 }, (_, i) => 100 + i));
    await act(async () => pagerOf(list.now())!.onPage(1));
    expect(list.now().page.rows[0]).toBe(50);
  });

  it("reads a page with what else it needs", async () => {
    const answers = server(() => total);
    const doubled = async (at: string): Promise<Numbers> => {
      const page = await answers(at);
      return { ...page, rows: page.rows.map((row) => row * 2) };
    };
    const served = { address: address(50), page: await doubled(address(50)) };
    const list = await running<Given, PagedRead<Numbers>>((given) => usePagedRead(given.address, given.served, doubled), { address, served });
    await act(async () => pagerOf(list.now())!.onPage(1));
    expect(list.now().page.rows[0]).toBe(100);
    expect(read).not.toHaveBeenCalled();
  });

  it("starts from the first page when something else is asked of it, or another size", async () => {
    const { list, served } = await start();
    await act(async () => pagerOf(list.now())!.onPage(1));
    await act(async () => pagerOf(list.now())!.onSize(100));
    expect([pagerOf(list.now())!.page, list.now().page.rows.length]).toEqual([0, 100]);
    await act(async () => pagerOf(list.now())!.onPage(1));
    await list.give({ address: listAddress("/numbers", { search: "ada" }), served });
    expect(pagerOf(list.now())!.page).toBe(0);
    expect(read).toHaveBeenLastCalledWith("/numbers?search=ada&limit=100");
  });

  it("reads the page shown again when the page of the client was, and goes back when it is gone", async () => {
    const { list } = await start();
    await act(async () => pagerOf(list.now())!.onPage(1));
    await act(async () => pagerOf(list.now())!.onPage(2));
    total = 90;
    const again = { address: address(50), page: await server(() => total)(address(50)) };
    await list.give({ address, served: again });
    await act(async () => undefined);
    expect([pagerOf(list.now())!.page, list.now().page.rows.length]).toEqual([1, 40]);
  });

  it("has no pager when it fits in the smallest page, and offers the whole of a short one", async () => {
    total = 40;
    const { list } = await start();
    expect(pagerOf(list.now())!.size).toBe(0);
    total = 20;
    const short = { address: address(50), page: await server(() => total)(address(50)) };
    await list.give({ address, served: short });
    expect(list.now().pager).toBeNull();
  });
});

describe("a list whose length the server does not say", () => {
  interface Open {
    readonly items: readonly number[];
    readonly next: string | null;
  }
  const address = coursesAddress("c");
  const pager = (list: PagedRead<Open>) => (list.pager as { readonly props: { readonly page: number; readonly size: number; readonly total: number; readonly more: boolean; readonly onPage: (page: number) => void; readonly onSize: (size: number) => void } } | null)?.props;
  const start = async (total: () => number) => {
    const counted = server(total);
    const answers = async (at: string): Promise<Open> => {
      const { rows, next } = await counted(at);
      return { items: rows, next };
    };
    read.mockReset();
    read.mockImplementation(answers);
    const served = { address: address(50), page: await answers(address(50)) };
    type Shown = { readonly address: PageAddress; readonly served: Served<Open> };
    return { answers, list: await running<Shown, PagedRead<Open>>((given) => usePagedRead(given.address, given.served), { address, served }) };
  };

  it("says how many are known and whether more follow", () => {
    expect(lengthOf({ items: [1, 2], next: "2" }, 50)).toEqual({ total: 52, more: true });
    expect(lengthOf({ items: [1, 2], next: null }, 50)).toEqual({ total: 52, more: false });
    expect(lengthOf({ total: 120, next: "2" }, 50)).toEqual({ total: 120, more: false });
  });

  it("goes on while more follow, and back", async () => {
    const { list } = await start(() => 120);
    expect(pager(list.now())).toMatchObject({ page: 0, size: 50, total: 50, more: true });
    await act(async () => pager(list.now())!.onPage(1));
    expect(read).toHaveBeenLastCalledWith("/courses/categories/c/courses?limit=50&after=50");
    expect(pager(list.now())).toMatchObject({ page: 1, total: 100, more: true });
    await act(async () => pager(list.now())!.onPage(2));
    expect(pager(list.now())).toMatchObject({ page: 2, total: 120, more: false });
    expect(list.now().page.items).toHaveLength(20);
    await act(async () => pager(list.now())!.onPage(3));
    expect(pager(list.now())!.page, "nothing follows the last one").toBe(2);
    await act(async () => pager(list.now())!.onPage(1));
    expect(list.now().page.items[0]).toBe(50);
  });

  it("goes back when the rows of the last page are gone, and has no pager when it is short", async () => {
    let total = 60;
    const { answers, list } = await start(() => total);
    await act(async () => pager(list.now())!.onPage(1));
    expect(list.now().page.items).toHaveLength(10);
    total = 50;
    await list.give({ address, served: { address: address(50), page: await answers(address(50)) } });
    await act(async () => undefined);
    expect([pager(list.now())!.page, list.now().page.items.length]).toEqual([0, 50]);
    total = 25;
    await list.give({ address, served: { address: address(50), page: await answers(address(50)) } });
    expect(list.now().pager).toBeNull();
  });
});

describe("what the lists of the people of a course ask", () => {
  it("is those who take part, unless the address says others", () => {
    expect(gradesAddress("c", GRADED)(50)).toBe("/records/courses/c/grader-report?active=true&limit=50");
    expect(gradesAddress("c", askedOf(GRADED, { q: " ada ", who: "all", tab: "report" }))(50, "x")).toBe("/records/courses/c/grader-report?search=ada&limit=50&after=x");
    expect(progressAddress("c", askedOf(FOLLOWED, { who: "left", state: "completed" }))(1)).toBe("/progress/courses/c/progress-report?active=false&completed=true&limit=1");
    expect(peopleAddress("c", EVERYONE)(25)).toBe("/enrol/courses/c/people?limit=25");
    expect(peopleAddress("c", { q: "", status: "suspended" })(25)).toBe("/enrol/courses/c/people?status=suspended&limit=25");
  });

  it("counts a person once, however many ways they came in by", () => {
    const enrolment = (id: string, account: string) => ({ id, account, name: account }) as ParticipantView;
    expect(once([enrolment("1", "ada"), enrolment("2", "lin"), enrolment("3", "ada")]).map((person) => person.account)).toEqual(["ada", "lin"]);
  });
});
