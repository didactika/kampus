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

/** The pages an activity offers: to whom, and when each means something. */

import { describe, expect, it } from "vitest";

import { activityPlaces, limitsOf, offers, type PlacesOf } from "../../src/features/course/activity/places";
import { RESERVED_PAGES } from "../../src/host/activity";

const EVERYTHING = new Set(["activities.module.manage", "access.review", "access.override.update", "activities.exception.manage", "records.view_all"]);
const places = (change: Partial<PlacesOf> = {}) =>
  activityPlaces({ features: ["exceptions"], settings: { due_at: "2030-01-15T09:00:00Z" }, can: EVERYTHING, graded: true, pages: [{ code: "handed-in", label: "work.pages.in", icon: "inbox" }], icon: "description", ...change });
const ids = ({ tabs, more }: ReturnType<typeof places>) => [tabs.map(({ id }) => id), more.map(({ id }) => id)];

describe("the pages of an activity", () => {
  it("are the activity, those of its type, its settings and, less used, the rest", () => {
    expect(ids(places())).toEqual([["", "handed-in", "settings"], ["permissions", "exceptions", "history"]]);
  });

  it("are only the activity and what its type offers for whoever learns", () => {
    expect(ids(places({ can: new Set(["records.view_own"]) }))).toEqual([["", "handed-in"], []]);
  });

  it("need both reading and changing the permissions to change them", () => {
    expect(offers(places({ can: new Set(["access.review"]) }), "permissions")).toBe(false);
  });

  it("have no exceptions when nothing is limited or the type takes none, nor grades when it is not graded", () => {
    expect(offers(places({ settings: {} }), "exceptions")).toBe(false);
    expect(offers(places({ features: [] }), "exceptions")).toBe(false);
    expect(offers(places({ graded: false }), "history")).toBe(false);
  });

  it("keep to the addresses no type may take", () => {
    const own = [...places({ pages: [] }).tabs, ...places().more].map(({ id }) => id).filter(Boolean);
    expect(own.sort()).toEqual([...RESERVED_PAGES].sort());
  });
});

it("a time or a number of attempts of zero limits nothing", () => {
  expect(limitsOf({ opens_at: "", closes_at: "2030-01-15T09:00:00Z", time_limit_seconds: 0, attempts: 2 })).toEqual(["closes_at", "attempts"]);
});

it("a last moment may be said for one person where work has a due date and may have one", () => {
  expect(limitsOf({ due_at: "2030-01-15T09:00:00Z", cutoff_at: null })).toEqual(["due_at", "cutoff_at"]);
  expect(limitsOf({ due_at: "2030-01-15T09:00:00Z" })).toEqual(["due_at"]);
  expect(limitsOf({ due_at: null, cutoff_at: null })).toEqual([]);
});
