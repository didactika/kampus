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

"use client";

/**
 * A list of the server shown a page at a time, however long it is: the first page comes with the page of the client and
 * the others are read as they are asked for. It goes back to the first one when something else is asked of the list, and
 * reads the page shown again when the page of the client was read again, such as after a change.
 */

import { useEffect, useRef, useState, type ReactNode } from "react";

import { pageSizes } from "@kampus/ui";

import { browserApi } from "../../api/browser";
import { useRead } from "../shell/useRead";
import { ListPager } from "./ListPager";
import { AT_ONCE, lengthOf, type ListPage, type PageAddress, TABLE_SIZE, TABLE_SIZES } from "./pages";

/** The page the server read with the page of the client, and where. */
export interface Served<P extends ListPage> {
  readonly address: string;
  readonly page: P;
}

/** What `usePagedRead` gives. */
export interface PagedRead<P extends ListPage> {
  /** The page shown: the last one read while another is on its way. */
  readonly page: P;
  /** Whether another page is on its way. */
  readonly reading: boolean;
  /** Why the page asked for could not be read, if it could not. */
  readonly failure: unknown;
  /** Asks for it again. */
  readonly again: () => void;
  /** Its pager, or nothing for a list that fits in the smallest page. */
  readonly pager: ReactNode;
}

/**
 * `const { page, pager } = usePagedRead(listAddress(path, { search }), { address, page })`; a page made of several
 * requests, such as with the names of those its rows tell, is read with `load`, as in `useRead`.
 */
export function usePagedRead<P extends ListPage>(address: PageAddress, served: Served<P>, load: (address: string) => Promise<P> = browserApi<P>): PagedRead<P> {
  const [asked, setAsked] = useState<number>(TABLE_SIZE);
  /** The cursors of the pages gone through, of the list they belong to. */
  const [walk, setWalk] = useState<{ readonly of: string; readonly cursors: readonly string[] }>({ of: "", cursors: [] });
  const limit = asked === 0 ? AT_ONCE : asked;
  const first = address(limit);
  const cursors = walk.of === first ? walk.cursors : [];
  const wanted = address(limit, cursors.at(-1));
  const here = wanted === served.address;
  const { data, reading, failure, again } = useRead<P>(here ? null : wanted, load);
  const last = useRef(served.page);
  const answer = here ? served.page : data;
  if (answer) last.current = answer;
  const page = last.current;
  const before = cursors.length * limit;
  const { total, more } = lengthOf(page, before);

  const known = useRef(served.page);
  useEffect(() => {
    if (known.current === served.page) return;
    known.current = served.page;
    again();
  }, [served.page, again]);

  // The rows of the last page may be gone, such as after taking them out: the page before is then the last.
  const empty = answer !== undefined && cursors.length > 0 && before >= lengthOf(answer, before).total;
  useEffect(() => {
    if (empty) setWalk((now) => ({ ...now, cursors: now.cursors.slice(0, -1) }));
  }, [empty]);

  const move = (to: number) => {
    if (to < cursors.length) setWalk({ of: first, cursors: cursors.slice(0, to) });
    else if (answer?.next && !reading) setWalk({ of: first, cursors: [...cursors, answer.next] });
  };
  const offered = pageSizes(more ? Infinity : total, 0, TABLE_SIZES, AT_ONCE);
  const pager =
    more || total > TABLE_SIZES[0] ? <ListPager total={total} more={more} page={cursors.length} size={offered.includes(limit) ? limit : 0} sizes={TABLE_SIZES} allUpTo={AT_ONCE} onPage={move} onSize={setAsked} /> : null;
  return { page, reading, failure, again, pager };
}
