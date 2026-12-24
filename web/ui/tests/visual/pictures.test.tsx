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
 * How every component and pattern looks, in light and in dark, against the picture kept of it. A picture shows a few
 * things that go together, so a difference says at once where it is. The pictures are made and compared in one image
 * of the browser, so they are the same everywhere (`npm run visual -w @kampus/ui`).
 */

/// <reference types="vite/client" />

import "@fontsource-variable/inter/index.css";

import Box from "@mui/material/Box";
import Stack from "@mui/material/Stack";
import Tab from "@mui/material/Tab";
import Tabs from "@mui/material/Tabs";
import Typography from "@mui/material/Typography";
import { useEffect, type ReactNode } from "react";
import { afterEach, describe, expect, it } from "vitest";
import { render } from "vitest-browser-react";
import { page, userEvent, type Locator } from "vitest/browser";

import {
  Button,
  ButtonGroup,
  ChangesBar,
  ConfirmDialog,
  CoverArt,
  FactList,
  FilterGroup,
  Icon,
  IconTile,
  KampusThemeProvider,
  ListToolbar,
  Loading,
  MultiSelectField,
  NavTabs,
  OrderButtons,
  Pager,
  PillSelect,
  ProgressRing,
  Row,
  RowList,
  ScrollRegion,
  SectionCard,
  SelectField,
  SelectionBar,
  StatusBadge,
  Tally,
  TextField,
  ToastProvider,
  ViewToggle,
  VisuallyHidden,
  useToast,
  type ButtonTone,
  type StatusTone,
} from "../../src";

/** Something to look at. */
interface Picture {
  /** The name of its file. */
  readonly name: string;
  /** The components and patterns it shows. */
  readonly shows: readonly string[];
  readonly node: ReactNode;
  /** What is done before looking, such as opening a list. */
  readonly before?: () => Promise<void>;
  /** The part to look at, when it is not in the place of the picture, such as a dialog; everything otherwise. */
  readonly part?: () => Locator;
}

const nothing = () => {};
const TONES: readonly ButtonTone[] = ["primary", "danger", "success"];
const STATES: readonly (readonly [StatusTone, string])[] = [["neutral", "12"], ["primary", "Open"], ["accent", "New"], ["info", "Scheduled"], ["success", "Done"], ["warning", "Due tomorrow"], ["danger", "Failed"]];
const LANGUAGES = [{ value: "en", label: "English" }, { value: "es", label: "Español" }, { value: "fr", label: "Français", disabled: true }];
const SUBJECTS = [{ value: "algebra", label: "Algebra", group: "Sciences" }, { value: "botany", label: "Botany", group: "Sciences" }, { value: "history", label: "History", group: "Humanities" }];
const COURSE_TABS = [{ id: "course", label: "Course", icon: "school", href: "#course" }, { id: "settings", label: "Settings", icon: "settings", href: "#settings" }, { id: "people", label: "Participants", icon: "groups", href: "#people" }, { id: "activities", label: "Activities", icon: "assignment", href: "#activities" }, { id: "grades", label: "Grades", icon: "grading", href: "#grades" }, { id: "progress", label: "Progress", icon: "trending_up", href: "#progress" }];
const VIEWS = [{ value: "grid", label: "Cards", icon: "grid_view" }, { value: "list", label: "List", icon: "view_list" }];
const PAGER = { perPage: "Items per page", all: "All", previous: "Previous page", next: "Next page", range: (from: number, to: number, total: number) => `${from}–${to} of ${total}` };

/** Tells one result of each tone as soon as it is on the page. */
function Results() {
  const toast = useToast();
  useEffect(() => {
    toast("The course was copied", "success");
    toast("The connection is slow", "warning");
    toast("The grade could not be saved", "danger");
  }, [toast]);
  return null;
}

/** Things one beside another. */
const Together = ({ children }: { readonly children: ReactNode }) => (
  <Stack direction="row" useFlexGap sx={{ flexWrap: "wrap", alignItems: "center", gap: 1.5 }}>
    {children}
  </Stack>
);

const PICTURES: readonly Picture[] = [
  {
    name: "text",
    shows: [],
    node: (
      <>
        {(["h1", "h2", "h3", "h4", "h5", "h6", "subtitle1", "subtitle2", "body1", "body2", "caption"] as const).map((variant) => (
          <Typography key={variant} variant={variant} component="p">
            Organic chemistry, 2nd year
          </Typography>
        ))}
        <Typography color="text.secondary">Every Monday at 10:00</Typography>
      </>
    ),
  },
  {
    name: "buttons",
    shows: ["Button"],
    node: (
      <>
        {TONES.map((tone) => (
          <Together key={tone}>
            {(["filled", "tonal", "elevated", "outlined", "text"] as const).map((variant) => (
              <Button key={variant} variant={variant} tone={tone} icon={variant === "tonal" ? "edit" : undefined}>
                Save
              </Button>
            ))}
          </Together>
        ))}
        <Together>
          <Button variant="filled" disabled>
            Unavailable
          </Button>
          <Button disabled>Unavailable</Button>
          <Button variant="filled" size="small">
            Small
          </Button>
          <Button variant="filled" size="large">
            Large
          </Button>
        </Together>
      </>
    ),
  },
  {
    name: "button-groups",
    shows: ["ButtonGroup"],
    node: (
      <>
        <ButtonGroup label="Period" connected>
          <Button>Day</Button>
          <Button>Week</Button>
          <Button>Month</Button>
        </ButtonGroup>
        <ButtonGroup label="Actions">
          <Button variant="filled">Save</Button>
          <Button variant="text">Cancel</Button>
        </ButtonGroup>
      </>
    ),
  },
  {
    name: "text-fields",
    shows: ["TextField"],
    node: (
      <>
        <TextField label="Name" hint="As it appears on the certificate" defaultValue="Lea Ferrer" required />
        <TextField label="Code" error="The code has expired" defaultValue="100001" width="short" />
        <TextField label="Address" placeholder="Street and number" />
        <TextField label="Campus" defaultValue="Example campus" disabled width="medium" />
      </>
    ),
  },
  {
    name: "select-fields",
    shows: ["SelectField", "MultiSelectField"],
    node: (
      <>
        <SelectField label="Language" options={LANGUAGES} hint="The one the pages are written in" />
        <SelectField label="Second language" options={LANGUAGES} error="Choose another one" width="medium" />
        <MultiSelectField label="Subjects" options={SUBJECTS} defaultValue={["algebra", "history"]} />
        <MultiSelectField label="Groups" options={[]} placeholder="Search" disabled />
      </>
    ),
  },
  {
    name: "select-field-open",
    shows: ["SelectField"],
    node: <SelectField label="Language" options={LANGUAGES} width="medium" />,
    before: () => userEvent.click(page.getByRole("combobox")),
    part: () => page.getByRole("listbox"),
  },
  {
    name: "multi-select-field-open",
    shows: ["MultiSelectField"],
    node: <MultiSelectField label="Subjects" options={SUBJECTS} defaultValue={["algebra"]} width="medium" />,
    before: () => userEvent.click(page.getByRole("combobox")),
    part: () => page.getByRole("listbox"),
  },
  {
    name: "badges-and-icons",
    shows: ["StatusBadge", "Icon", "IconTile", "VisuallyHidden"],
    node: (
      <>
        <Together>
          {STATES.map(([tone, label]) => (
            <StatusBadge key={tone} tone={tone} label={label} />
          ))}
          <VisuallyHidden>Read out and never shown</VisuallyHidden>
        </Together>
        <Together>
          {(["small", "medium", "large"] as const).map((size) => (
            <Icon key={size} name="school" size={size} />
          ))}
          {(["small", "medium", "large"] as const).map((size) => (
            <IconTile key={size} name="school" size={size} />
          ))}
          {(["success", "warning", "error", "info"] as const).map((tone) => (
            <IconTile key={tone} name="info" tone={tone} />
          ))}
          <IconTile text="3" />
        </Together>
      </>
    ),
  },
  {
    name: "progress",
    shows: ["Loading", "ProgressRing"],
    node: (
      <Together>
        <Loading label="Loading courses" />
        <Loading contained label="Saving" />
        <ProgressRing value={0} label="Not started" />
        <ProgressRing value={40} label="Under way" />
        <ProgressRing value={100} label="Complete" size={64} />
      </Together>
    ),
  },
  {
    name: "tallies",
    shows: ["Tally"],
    node: (
      <Stack spacing={1} sx={{ maxInlineSize: 480 }}>
        <Tally value={0} total={30} label="Monday" text="0 · 0%" />
        <Tally value={12} total={30} label="Tuesday" text="12 · 40%" />
        <Tally value={30} total={30} label="Friday" text="30 · 100%" />
      </Stack>
    ),
  },
  {
    name: "confirm-dialog",
    shows: ["ConfirmDialog"],
    node: (
      <ConfirmDialog open title="Delete the course?" confirmLabel="Delete" cancelLabel="Cancel" onConfirm={nothing} onClose={nothing}>
        Its activities and grades are deleted too.
      </ConfirmDialog>
    ),
    part: () => page.getByRole("dialog"),
  },
  {
    name: "toasts",
    shows: ["Toasts"],
    node: (
      <Box sx={{ blockSize: 260 }}>
        <ToastProvider closeLabel="Dismiss" lifetime={600_000}>
          <Results />
        </ToastProvider>
      </Box>
    ),
    before: () => expect.element(page.getByRole("alert")).toBeVisible(),
    part: () => page.elementLocator(page.getByRole("alert").element().parentElement ?? document.body),
  },
  {
    name: "changes-bar",
    shows: ["ChangesBar"],
    node: <ChangesBar open label="Profile" message="2 unsaved changes" saveLabel="Save" discardLabel="Discard" onSave={nothing} onDiscard={nothing} />,
    part: () => page.getByRole("region", { name: "Profile" }),
  },
  {
    name: "selection-bar",
    shows: ["SelectionBar"],
    node: (
      <SelectionBar count={2} label="Actions on the people chosen" message="2 chosen" clearLabel="Clear the selection" onClear={nothing}>
        <Button icon="mail">Write</Button>
        <Button tone="danger" icon="delete">
          Delete
        </Button>
      </SelectionBar>
    ),
    part: () => page.getByRole("toolbar"),
  },
  {
    name: "list-toolbar",
    shows: ["ListToolbar", "ViewToggle", "FilterGroup"],
    node: (
      <>
        <ListToolbar
          search="chemistry"
          onSearch={nothing}
          searchLabel="Search courses"
          filtersLabel="Filters"
          resetLabel="Reset"
          activeFilters={2}
          filters={<span />}
          view={<ViewToggle label="View" value="grid" onChange={nothing} options={VIEWS} />}
          actions={
            <Button variant="filled" icon="add">
              Add
            </Button>
          }
        />
        <FilterGroup title="State" values={[{ value: "draft", label: "Draft", count: 3 }, { value: "published", label: "Published" }]} selected={["draft"]} onChange={nothing} />
      </>
    ),
  },
  {
    name: "pager",
    shows: ["Pager"],
    node: (
      <>
        <Pager total={62} page={0} size={12} onPage={nothing} onSize={nothing} labels={PAGER} />
        <Pager total={62} page={2} size={12} onPage={nothing} onSize={nothing} labels={PAGER} />
        <Pager total={4} page={0} size={0} onPage={nothing} onSize={nothing} labels={PAGER} />
      </>
    ),
  },
  {
    name: "pill-select",
    shows: ["PillSelect"],
    node: (
      <Together>
        <PillSelect label="Order" icon="sort" value="name" onChange={nothing} options={[{ value: "name", label: "By name" }, { value: "date", label: "By date" }]} />
        <PillSelect label="Size" compact value="12" onChange={nothing} options={[{ value: "12", label: "12" }, { value: "24", label: "24" }]} />
      </Together>
    ),
  },
  {
    name: "row-list",
    shows: ["RowList", "OrderButtons"],
    node: (
      <RowList label="Sections">
        {["Atoms", "Bonds", "Reactions"].map((title, index) => (
          <Row key={title} icon="folder" title={title} meta={`${index + 2} activities`} marked={index === 1} actions={<OrderButtons index={index} count={3} onMove={nothing} labels={{ up: `Move ${title} up`, down: `Move ${title} down` }} />} />
        ))}
        <Row icon="error" tone="error" title="Solutions" meta="Could not be read" />
        <Row icon="folder" title="Mixtures of more than two substances" status={<StatusBadge label="Draft" tone="neutral" />} meta="No activities" />
      </RowList>
    ),
  },
  {
    name: "section-cards",
    shows: ["SectionCard", "ScrollRegion"],
    node: (
      <>
        <SectionCard title="Enrolment" lead="Who may come into the course, and until when." icon="school" actions={<Button>Change</Button>}>
          <Typography variant="body2">28 participants</Typography>
        </SectionCard>
        <SectionCard title="Grades" dense>
          <ScrollRegion label="Grades of the group" framed>
            <Box sx={{ inlineSize: 900, p: 2, typography: "body2" }}>Lea Ferrer, 7.5 of 10</Box>
          </ScrollRegion>
        </SectionCard>
      </>
    ),
  },
  {
    name: "fact-list",
    shows: ["FactList"],
    node: (
      <SectionCard title="About the course">
        <FactList facts={[{ label: "Teacher", value: "Lea Ferrer" }, { label: "Language", value: "English" }, false, { label: "State", value: <StatusBadge tone="success" label="Open" /> }]} />
      </SectionCard>
    ),
  },
  {
    name: "nav-tabs",
    shows: ["NavTabs"],
    node: (
      <>
        <NavTabs label="Organic chemistry" tabs={COURSE_TABS} more={[{ id: "calendar", label: "Calendar", icon: "calendar_month", href: "#calendar" }]} moreLabel="More" current="grades" />
        <NavTabs dense label="Grades" tabs={COURSE_TABS.slice(0, 3)} moreLabel="More" current="course" />
      </>
    ),
  },
  {
    name: "tabs-of-a-page",
    shows: [],
    node: (
      <Tabs value="ways" aria-label="Participants">
        <Tab value="people" label="People" />
        <Tab value="ways" label="Ways in" />
        <Tab value="requests" label="Requests" />
      </Tabs>
    ),
  },
  {
    name: "covers",
    shows: ["CoverArt"],
    node: (
      <Box sx={{ display: "grid", gridTemplateColumns: "repeat(3, 1fr)", gap: 2 }}>
        {["algebra", "botany", "history"].map((seed) => (
          <CoverArt key={seed} seed={seed} icon="school" />
        ))}
      </Box>
    ),
  },
];

/** Shows a picture in a scheme, once its fonts are read and with the pointer away from everything. */
async function show(picture: Picture, scheme: "light" | "dark"): Promise<Locator> {
  localStorage.setItem("kampus-scheme", scheme);
  document.documentElement.dataset["theme"] = scheme;
  document.documentElement.lang = "en";
  await render(
    <KampusThemeProvider>
      <Stack data-testid="picture" sx={{ gap: 2, p: 3, inlineSize: 720, bgcolor: "background.default" }}>
        {picture.node}
      </Stack>
    </KampusThemeProvider>,
  );
  await Promise.all([400, 500, 600, 700].map((weight) => document.fonts.load(`${weight} 16px "Inter Variable"`)));
  await document.fonts.ready;
  await picture.before?.();
  await userEvent.hover(document.documentElement, { position: { x: 1, y: 1 } });
  return picture.part?.() ?? page.getByTestId("picture");
}

afterEach(() => {
  delete document.documentElement.dataset["theme"];
  localStorage.clear();
});

describe.each(["light", "dark"] as const)("in the %s scheme", (scheme) => {
  it.each(PICTURES)("$name look as in their picture", async (picture) => {
    const part = await show(picture, scheme);
    await expect.element(part).toMatchScreenshot(`${picture.name}-${scheme}`);
  });
});

it("every component and pattern is in a picture", () => {
  const made = Object.keys(import.meta.glob("../../src/{components,patterns}/*/index.ts")).map((file) => file.split("/").at(-2));
  const shown = new Set(PICTURES.flatMap((picture) => picture.shows));
  expect(made.length).toBeGreaterThan(20);
  expect(made.filter((name) => !shown.has(name ?? ""))).toEqual([]);
});
