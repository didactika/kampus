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
// @package   web/ui
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------


/**
 * The patterns in a real browser: the pager offers only the sizes a list needs, the toolbar searches after a pause
 * and counts the filters on, filters toggle, and a page made of them has no accessibility violations.
 */

import axe from "axe-core";
import Tab from "@mui/material/Tab";
import Tabs from "@mui/material/Tabs";
import { describe, expect, it } from "vitest";
import { render } from "vitest-browser-react";
import { userEvent } from "vitest/browser";
import { useState } from "react";

import { CoverArt, FilterGroup, KampusThemeProvider, ListToolbar, NavTabs, OrderButtons, Pager, PillSelect, ProgressRing, Row, RowList, ScrollRegion, SectionCard, SelectionBar, Tally, ViewToggle, moved, pageSize, pageSizes } from "../src";

const labels = {
  perPage: "Items per page",
  all: "All",
  previous: "Previous page",
  next: "Next page",
  range: (from: number, to: number, total: number, more: boolean) => `${from}–${to} of ${more ? "more than " : ""}${total}`,
};

const PAGES = [{ id: "course", label: "Course", href: "#course" }, { id: "people", label: "Participants", href: "#people" }, { id: "grades", label: "Grades", href: "#grades" }, { id: "progress", label: "Progress", href: "#progress" }];

describe("the list in the chrome of a list", () => {
  it("says what it chooses when that is everything, whose value is empty", async () => {
    const options = [{ value: "", label: "Any state" }, { value: "done", label: "Done" }];
    const screen = await render(
      <KampusThemeProvider>
        <PillSelect label="State" value="" onChange={() => undefined} options={options} />
      </KampusThemeProvider>,
    );
    await expect.element(screen.getByRole("combobox", { name: "State" })).toHaveTextContent("Any state");
  });

  it("never takes more width than there is, however long its options are, and tells one whole when it opens", async () => {
    const long = "Those who meet on the second Thursday of every month in the library";
    const screen = await render(
      <KampusThemeProvider>
        <div data-testid="room" style={{ display: "flex", inlineSize: 260 }}>
          <PillSelect label="Group" icon="groups" value="" onChange={() => undefined} options={[{ value: "", label: "Everyone" }, { value: "library", label: long }]} />
        </div>
      </KampusThemeProvider>,
    );
    const room = screen.getByTestId("room").element();
    expect(room.scrollWidth).toBeLessThanOrEqual(room.clientWidth);
    await screen.getByRole("combobox", { name: "Group" }).click();
    await expect.element(screen.getByRole("option", { name: long })).toBeVisible();
  });
});

describe("the tally", () => {
  it("draws the share of the whole and reads its number, and nothing is a share of nobody", async () => {
    const screen = await render(
      <KampusThemeProvider>
        <Tally value={12} total={30} label="Monday" text="12 · 40 %" />
        <Tally value={0} total={0} label="Tuesday" text="0" />
      </KampusThemeProvider>,
    );
    const monday = screen.getByRole("progressbar", { name: "Monday" });
    await expect.element(monday).toHaveAttribute("aria-valuenow", "40");
    await expect.element(monday).toHaveAttribute("aria-valuetext", "12 · 40 %");
    await expect.element(screen.getByRole("progressbar", { name: "Tuesday" })).toHaveAttribute("aria-valuenow", "0");
  });
});

describe("the pager", () => {
  it("offers 12, 24, 48 and 96 only below the size of the list, and All up to 500", () => {
    expect(pageSizes(20)).toEqual([12, 0]);
    expect(pageSizes(46)).toEqual([12, 24, 0]);
    expect(pageSizes(5), "a list smaller than every size offers only All").toEqual([0]);
    expect(pageSize(12, 5), "and shows it whole").toBe(0);
    expect(pageSizes(10, 0, [5, 10, 200]), "only the sizes smaller than the list, then All").toEqual([5, 0]);
    expect(pageSize(200, 10, 0, [5, 10, 200])).toBe(5);
    expect(pageSizes(900)).toEqual([12, 24, 48, 96]);
    expect(pageSize(25, 100), "a size not offered falls back to 12, never to the whole list").toBe(12);
    expect(pageSize(0, 100), "the whole list only on purpose").toBe(0);
    expect(pageSizes(36, 8)).toEqual([8, 12, 24, 0]);
    expect(pageSize(8, 36, 8), "a preferred size is offered").toBe(8);
    expect(pageSize(10000, 900)).toBe(12);
    expect(pageSize(24, 46)).toBe(24);
  });

  it("hides the choice of size when a list leaves only one", async () => {
    const screen = await render(
      <KampusThemeProvider>
        <Pager total={4} page={0} size={0} onPage={() => {}} onSize={() => {}} labels={labels} />
      </KampusThemeProvider>,
    );
    expect(screen.container.querySelector('[role="combobox"]'), "no choice with a single size").toBeNull();
  });

  it("moves between pages and says the range", async () => {
    function Page() {
      const [page, setPage] = useState(0);
      return <Pager total={62} page={page} size={12} onPage={setPage} onSize={() => {}} labels={labels} />;
    }
    const screen = await render(
      <KampusThemeProvider>
        <Page />
      </KampusThemeProvider>,
    );
    await expect.element(screen.getByText("1–12 of 62")).toBeVisible();
    expect((screen.getByRole("button", { name: "Previous page" }).element() as HTMLButtonElement).disabled).toBe(true);
    await userEvent.click(screen.getByRole("button", { name: "Next page" }));
    await expect.element(screen.getByText("13–24 of 62")).toBeVisible();
  });

  it("goes on while more follow, when nobody says how many", async () => {
    function Page() {
      const [page, setPage] = useState(0);
      return <Pager total={(page + 1) * 12} more={page < 1} page={page} size={12} onPage={setPage} onSize={() => {}} labels={labels} />;
    }
    const screen = await render(
      <KampusThemeProvider>
        <Page />
      </KampusThemeProvider>,
    );
    await expect.element(screen.getByText("1–12 of more than 12")).toBeVisible();
    await userEvent.click(screen.getByRole("button", { name: "Next page" }));
    await expect.element(screen.getByText("13–24 of 24")).toBeVisible();
    await expect.element(screen.getByRole("button", { name: "Next page" })).toBeDisabled();
  });
});

describe("the order of a list", () => {
  it("changes one place at a time, with the arrow that leads nowhere disabled", async () => {
    function List() {
      const [items, setItems] = useState(["Algebra", "Botany", "Chemistry"]);
      return (
        <ol>
          {items.map((item, index) => (
            <li key={item}>
              <span data-item="">{item}</span>
              <OrderButtons index={index} count={items.length} onMove={(by) => setItems(moved(items, index, by))} labels={{ up: "Up", down: "Down" }} names={{ up: `Move ${item} up`, down: `Move ${item} down` }} />
            </li>
          ))}
        </ol>
      );
    }
    const screen = await render(
      <KampusThemeProvider>
        <List />
      </KampusThemeProvider>,
    );
    const order = () => [...screen.container.querySelectorAll("[data-item]")].map((item) => item.textContent);
    await expect.element(screen.getByRole("button", { name: "Move Algebra up" })).toBeDisabled();
    await expect.element(screen.getByRole("button", { name: "Move Chemistry down" })).toBeDisabled();
    await userEvent.click(screen.getByRole("button", { name: "Move Algebra down" }));
    expect(order()).toEqual(["Botany", "Algebra", "Chemistry"]);
    expect(moved(["a", "b"], 0, -1), "nothing leaves the list").toEqual(["a", "b"]);
  });
});

describe("what may be done with the rows chosen", () => {
  it("shows only while some are, with a way to let them go", async () => {
    function List() {
      const [count, setCount] = useState(2);
      return (
        <SelectionBar count={count} label="Actions on the rows" message={`${count} chosen`} clearLabel="Clear the selection" onClear={() => setCount(0)}>
          <button type="button">Archive</button>
        </SelectionBar>
      );
    }
    const screen = await render(
      <KampusThemeProvider>
        <List />
      </KampusThemeProvider>,
    );
    await expect.element(screen.getByRole("toolbar", { name: "Actions on the rows" })).toBeVisible();
    await userEvent.click(screen.getByRole("button", { name: "Clear the selection" }));
    expect(screen.container.querySelector('[role="toolbar"]')).toBeNull();
  });
});

describe("what is wider than its place", () => {
  it("is reached and scrolled with the keyboard only while something does not show", async () => {
    const region = (width: number) => (
      <KampusThemeProvider>
        <div style={{ inlineSize: 200 }}>
          <ScrollRegion label="Grades">
            <div style={{ inlineSize: width }}>Physics</div>
          </ScrollRegion>
        </div>
      </KampusThemeProvider>
    );
    const screen = await render(region(600));
    await expect.element(screen.getByRole("region", { name: "Grades" })).toHaveAttribute("tabindex", "0");
    await screen.rerender(region(100));
    await expect.poll(() => screen.container.querySelector('[role="region"]')).toBeNull();
  });
});

describe("the list toolbar", () => {
  it("keeps the space a person types between two words", async () => {
    function List() {
      const [search, setSearch] = useState("");
      return <ListToolbar search={search} onSearch={(text) => setSearch(text.trim())} searchLabel="Search courses" filtersLabel="Filters" resetLabel="Reset" />;
    }
    const screen = await render(
      <KampusThemeProvider>
        <List />
      </KampusThemeProvider>,
    );
    const field = screen.getByRole("searchbox", { name: "Search courses" });
    await userEvent.type(field, "organic ");
    await new Promise((done) => setTimeout(done, 600));
    await userEvent.type(field, "chemistry");
    await expect.element(field).toHaveValue("organic chemistry");
  });

  it("searches after the person stops typing and shows how many filters are on", async () => {
    const searched: string[] = [];
    const screen = await render(
      <KampusThemeProvider>
        <ListToolbar
          search=""
          onSearch={(text) => searched.push(text)}
          searchLabel="Search courses"
          filtersLabel="Filters"
          resetLabel="Reset"
          activeFilters={2}
          filters={<FilterGroup title="State" values={[{ value: "draft", label: "Draft", count: 3 }]} selected={[]} onChange={() => {}} />}
        />
      </KampusThemeProvider>,
    );
    await userEvent.fill(screen.getByRole("searchbox", { name: "Search courses" }), "phys");
    expect(searched).toEqual([]);
    await expect.poll(() => searched).toEqual(["phys"]);
    await expect.element(screen.getByText("2")).toBeVisible();
    await userEvent.click(screen.getByRole("button", { name: "Filters" }));
    await expect.element(screen.getByRole("dialog", { name: "Filters" })).toBeVisible();
  });

  it("searches at once with Enter and on leaving the field, and only once", async () => {
    const searched: string[] = [];
    const screen = await render(
      <KampusThemeProvider>
        <ListToolbar search="" onSearch={(text) => searched.push(text)} searchLabel="Search courses" filtersLabel="Filters" resetLabel="Reset" actions={<button type="button">Open</button>} />
      </KampusThemeProvider>,
    );
    const field = screen.getByRole("searchbox", { name: "Search courses" });
    await userEvent.type(field, "phys{Enter}");
    expect(searched).toEqual(["phys"]);
    await userEvent.type(field, "ics");
    await userEvent.click(screen.getByRole("button", { name: "Open" }));
    expect(searched).toEqual(["phys", "physics"]);
    await new Promise((done) => setTimeout(done, 500));
    expect(searched).toEqual(["phys", "physics"]);
  });

  it("turns filter values on and off", async () => {
    function Page() {
      const [on, setOn] = useState<string[]>([]);
      return <FilterGroup title="State" values={[{ value: "draft", label: "Draft", count: 3 }, { value: "published", label: "Published" }]} selected={on} onChange={setOn} />;
    }
    const screen = await render(
      <KampusThemeProvider>
        <Page />
      </KampusThemeProvider>,
    );
    const draft = screen.getByRole("button", { name: "Draft · 3" });
    await userEvent.click(draft);
    expect(draft.element().getAttribute("aria-pressed")).toBe("true");
    await userEvent.click(draft);
    expect(draft.element().getAttribute("aria-pressed")).toBe("false");
  });
});

describe("the tabs of the pages of something", () => {
  const Course = ({ width, current }: { readonly width: number; readonly current: string }) => (
    <KampusThemeProvider>
      <div style={{ width }}>
        <NavTabs label="Physics" tabs={PAGES} more={[{ id: "bin", label: "Recycle bin", href: "#bin" }]} moreLabel="More" current={current} />
      </div>
    </KampusThemeProvider>
  );
  const names = (screen: { readonly container: HTMLElement }) => [...screen.container.querySelectorAll("nav a")].map((a) => a.textContent);

  it("are links that say which page is open, and keep what is rarely used in their menu", async () => {
    const screen = await render(<Course width={900} current="grades" />);
    await expect.element(screen.getByRole("link", { name: "Grades" })).toHaveAttribute("aria-current", "page");
    expect(names(screen)).toEqual(["Course", "Participants", "Grades", "Progress"]);
    await userEvent.click(screen.getByRole("button", { name: "More" }));
    const bin = screen.getByRole("menuitem", { name: "Recycle bin" });
    await expect.element(bin).toHaveAttribute("href", "#bin");
  });

  it("go into the menu when they do not fit, all but the page open", async () => {
    const screen = await render(<Course width={260} current="progress" />);
    await expect.poll(() => names(screen)).toEqual(["Course", "Progress"]);
    await userEvent.click(screen.getByRole("button", { name: "More" }));
    await expect.element(screen.getByRole("menuitem", { name: "Participants" })).toBeVisible();
    await expect.element(screen.getByRole("menuitem", { name: "Grades" })).toBeVisible();
  });

  it("name in the menu the page open when it is one of those kept there", async () => {
    const screen = await render(<Course width={900} current="bin" />);
    await expect.element(screen.getByRole("button", { name: "More: Recycle bin" })).toBeVisible();
  });
});

describe("a section in a card", () => {
  it("is named by its label when its title holds more than a text", async () => {
    const screen = await render(
      <KampusThemeProvider>
        <SectionCard label="Unit 1" title={<>Unit 1 <button>Rename</button></>} />
      </KampusThemeProvider>,
    );
    await expect.element(screen.getByRole("region", { name: "Unit 1", exact: true })).toBeVisible();
    await expect.element(screen.getByRole("heading", { name: "Unit 1", exact: true })).toBeVisible();
  });
});

describe("accessibility of the patterns", () => {
  for (const scheme of ["light", "dark"] as const) {
    it(`has no WCAG 2.2 AA violations in the ${scheme} scheme`, async () => {
      document.documentElement.dataset["theme"] = scheme;
      document.documentElement.lang = "en";
      document.title = "Patterns";
      await render(
        <KampusThemeProvider>
          <main>
            <h1>Patterns</h1>
            <ListToolbar
              search=""
              onSearch={() => {}}
              searchLabel="Search courses"
              filtersLabel="Filters"
              resetLabel="Reset"
              filters={<span />}
              view={<ViewToggle label="View" value="grid" onChange={() => {}} options={[{ value: "grid", label: "Cards", icon: "grid_view" }, { value: "list", label: "List", icon: "view_list" }]} />}
            />
            <FilterGroup title="State" values={[{ value: "draft", label: "Draft", count: 3 }]} selected={["draft"]} onChange={() => {}} />
            <CoverArt seed="physics" icon="science" />
            <ProgressRing value={40} label="Course progress" />
            <Tally value={12} total={30} label="Monday" text="12 · 40 %" />
            <NavTabs label="Physics" tabs={PAGES} moreLabel="More" current="course" />
            <Tabs value="ways" aria-label="Participants">
              <Tab value="people" label="People" />
              <Tab value="ways" label="Ways in" />
            </Tabs>
            <Pager total={62} page={0} size={12} onPage={() => {}} onSize={() => {}} labels={labels} />
          </main>
        </KampusThemeProvider>,
      );
      // Once what is appearing has its final colours.
      await Promise.allSettled(document.getAnimations().map((animation) => animation.finished));
      const result = await axe.run(document, { runOnly: { type: "tag", values: ["wcag2a", "wcag2aa", "wcag21aa", "wcag22aa"] } });
      expect(result.violations.map((v) => `${v.id}: ${v.nodes.map((n) => n.target.join(" ")).join(", ")}`)).toEqual([]);
      delete document.documentElement.dataset["theme"];
    });
  }
});

describe("the rows of a list", () => {
  it("say what each is with its actions, which only have a verb", async () => {
    const screen = await render(
      <KampusThemeProvider>
        <RowList label="Ways in">
          <Row title="With a key" actions={<button type="button">Delete</button>} />
          <Row title="By hand" actions={<button type="button">Delete</button>} />
        </RowList>
      </KampusThemeProvider>,
    );
    await expect.element(screen.getByRole("group", { name: "By hand" }).getByRole("button", { name: "Delete" })).toBeVisible();
    expect((await axe.run(screen.container)).violations).toEqual([]);
  });
});
