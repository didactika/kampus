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
 * The components in a real browser, with the MUI theme of a scope: they take part in forms, tie their hints and
 * errors to their fields, ask before acting, announce results, follow the theme of a scope and the overrides of
 * icons, and a page made of them has no accessibility violations in either scheme.
 */

import axe from "axe-core";
import { afterEach, describe, expect, it } from "vitest";
import { render } from "vitest-browser-react";
import { page, userEvent } from "vitest/browser";
import { useState, type AnchorHTMLAttributes, type ReactNode } from "react";
import { hydrateRoot } from "react-dom/client";
import { renderToString } from "react-dom/server";

import {
  Button,
  ButtonGroup,
  ChangesBar,
  ConfirmDialog,
  DIDACTIKA,
  Icon,
  KampusThemeProvider,
  ListToolbar,
  Loading,
  MultiSelectField,
  SelectField,
  StatusBadge,
  TextField,
  ToastProvider,
  overrideIcons,
  useToast,
  type ScopeTheme,
} from "../src/index";

/** A tree in the theme of a scope. */
function themed(node: ReactNode, theme: ScopeTheme = DIDACTIKA) {
  document.documentElement.lang = "en";
  document.title = "Components";
  return render(
    <KampusThemeProvider theme={theme}>
      <main>{node}</main>
    </KampusThemeProvider>,
  );
}

afterEach(() => {
  delete document.documentElement.dataset["theme"];
});

/** The accessibility violations of the page, with their rule and target. */
async function violations(): Promise<string[]> {
  const result = await axe.run(document, { runOnly: { type: "tag", values: ["wcag2a", "wcag2aa", "wcag21aa", "wcag22aa"] } });
  return result.violations.map((v) => `${v.id}: ${v.nodes.map((n) => n.target.join(" ")).join(", ")}`);
}

describe("form fields", () => {
  it("submit with the form, keep their label above them, and tie the hint and the error to the input", async () => {
    const submitted: FormData[] = [];
    const screen = await themed(
      <form
        onSubmit={(event) => {
          event.preventDefault();
          submitted.push(new FormData(event.currentTarget));
        }}
      >
        <TextField name="email" type="email" label="Email" hint="We send the confirmation here" required />
        <TextField name="code" label="Code" error="The code has expired" />
        <SelectField name="language" label="Language" options={[{ value: "en", label: "English" }, { value: "es", label: "Español" }]} />
        <Button type="submit" variant="filled">
          Save
        </Button>
      </form>,
    );
    const email = screen.getByRole("textbox", { name: /^Email/ });
    await userEvent.fill(email, "lea@example.org");
    await userEvent.click(screen.getByRole("button", { name: "Save" }));
    expect(submitted).toHaveLength(1);
    expect(submitted[0]!.get("email")).toBe("lea@example.org");
    expect(submitted[0]!.get("language")).toBe("en");

    const code = screen.getByLabelText("Code").element() as HTMLInputElement;
    expect(code.getAttribute("aria-invalid")).toBe("true");
    const described = code.getAttribute("aria-describedby")!.split(" ").map((id) => document.getElementById(id)?.textContent);
    expect(described).toEqual(["The code has expired"]);
    const hint = (email.element() as HTMLInputElement).getAttribute("aria-describedby");
    expect(document.getElementById(hint!)?.textContent).toBe("We send the confirmation here");
  });

  it("keep what is written before the page is alive", async () => {
    const searched: string[] = [];
    function Page() {
      const [name, setName] = useState("");
      const [note, setNote] = useState("one\r\ntwo");
      return (
        <KampusThemeProvider theme={DIDACTIKA}>
          <TextField label="Name" value={name} onChange={(event) => setName(event.target.value)} />
          <TextField label="Note" multiline value={note} onChange={(event) => setNote(`changed ${event.target.value}`)} />
          <ListToolbar search="" onSearch={(text) => searched.push(text)} searchLabel="Search courses" filtersLabel="Filters" resetLabel="Reset" />
          <output>{`Hello ${name}, ${note.startsWith("changed") ? "changed" : "as it was"}`}</output>
        </KampusThemeProvider>
      );
    }
    const place = document.createElement("div");
    document.body.append(place);
    place.innerHTML = renderToString(<Page />);
    const field = (label: string) => page.getByLabelText(label);
    await userEvent.fill(field("Name"), "Lea");
    await userEvent.fill(field("Search courses"), "algebra");
    expect(place.querySelector("output")!.textContent).toBe("Hello , as it was");

    const root = hydrateRoot(place, <Page />);
    await expect.poll(() => place.querySelector("output")!.textContent).toBe("Hello Lea, as it was");
    expect((field("Name").element() as HTMLInputElement).value).toBe("Lea");
    await expect.poll(() => searched).toEqual(["algebra"]);
    root.unmount();
    place.remove();
  });
});

describe("lists to choose from", () => {
  it("open a list of the design system, never the browser's, and choose with the keyboard", async () => {
    const chosen: string[] = [];
    const screen = await themed(
      <SelectField label="Language" options={[{ value: "en", label: "English" }, { value: "es", label: "Español" }]} onChange={(v) => chosen.push(v)} />,
    );
    expect(document.querySelector("select"), "no native list").toBeNull();
    await userEvent.click(screen.getByRole("combobox", { name: "Language" }));
    const listbox = screen.getByRole("listbox");
    await expect.element(listbox.getByRole("option", { name: "English" })).toHaveAttribute("aria-selected", "true");
    await userEvent.keyboard("{ArrowDown}{Enter}");
    expect(chosen).toEqual(["es"]);
    await expect.element(screen.getByRole("combobox", { name: "Language" })).toHaveTextContent("Español");
  });

  it("search inside a long list and still submit with the form", async () => {
    const zones = Array.from({ length: 30 }, (_, i) => ({ value: `Zone/${i}`, label: `Zone ${i}` }));
    const submitted: FormData[] = [];
    const screen = await themed(
      <form
        onSubmit={(event) => {
          event.preventDefault();
          submitted.push(new FormData(event.currentTarget));
        }}
      >
        <SelectField name="zone" label="Time zone" options={zones} defaultValue="Zone/0" searchPlaceholder="Search" noMatch="None" />
        <Button type="submit">Save</Button>
      </form>,
    );
    const search = screen.getByRole("combobox", { name: "Time zone" });
    await userEvent.fill(search, "Zone 17");
    await userEvent.click(screen.getByRole("option", { name: "Zone 17" }));
    await userEvent.click(screen.getByRole("button", { name: "Save" }));
    expect(submitted[0]!.get("zone")).toBe("Zone/17");
  });
});

describe("lists to choose several from", () => {
  it("show the options chosen as chips, stay open while choosing, take one away with Backspace and submit each", async () => {
    const submitted: FormData[] = [];
    const options = [
      { value: "a", label: "Art", group: "Humanities" },
      { value: "h", label: "History", group: "Humanities" },
      { value: "m", label: "Maths", group: "Sciences" },
    ];
    const screen = await themed(
      <form
        onSubmit={(event) => {
          event.preventDefault();
          submitted.push(new FormData(event.currentTarget));
        }}
      >
        <MultiSelectField name="subjects" label="Subjects" options={options} placeholder="Search" noMatch="None" />
        <Button type="submit">Save</Button>
      </form>,
    );
    expect(document.querySelector("select"), "no native list").toBeNull();
    const field = screen.getByRole("combobox", { name: "Subjects" });
    await userEvent.click(field);
    await expect.element(screen.getByText("Humanities")).toBeVisible();
    await userEvent.click(screen.getByRole("option", { name: "Art" }));
    await userEvent.click(screen.getByRole("option", { name: "Maths" }));
    await expect.element(screen.getByRole("option", { name: "Maths" })).toHaveAttribute("aria-selected", "true");
    await userEvent.fill(field, "Hist");
    await userEvent.click(screen.getByRole("option", { name: "History" }));
    await userEvent.fill(field, "");
    await userEvent.keyboard("{Backspace}");
    await userEvent.keyboard("{Escape}");
    await userEvent.click(screen.getByRole("button", { name: "Save" }));
    expect(submitted[0]!.getAll("subjects")).toEqual(["a", "m"]);
    expect(await violations()).toEqual([]);
  });
});

describe("lists searched somewhere else", () => {
  it("keep what was chosen although it is not among the options now offered", async () => {
    const chosen: string[][] = [];
    function Field() {
      const [value, setValue] = useState(["a", "z"]);
      return <MultiSelectField label="Subjects" options={[{ value: "a", label: "Art" }, { value: "m", label: "Maths" }]} value={value} onChange={(next) => (chosen.push([...next]), setValue([...next]))} placeholder="Search" noMatch="None" />;
    }
    const screen = await themed(<Field />);
    await userEvent.click(screen.getByRole("combobox", { name: "Subjects" }));
    await userEvent.click(screen.getByRole("option", { name: "Maths" }));
    expect(chosen.at(-1)!.slice().sort()).toEqual(["a", "m", "z"]);
  });

  it("offer every option they are given, whatever is typed, and say what is", async () => {
    const asked: string[] = [];
    const screen = await themed(<SelectField label="Course" options={[{ value: "1", label: "Organic chemistry" }]} value="" onChange={() => {}} onSearch={(words) => asked.push(words)} searchPlaceholder="Search" noMatch="None" />);
    const field = screen.getByRole("combobox", { name: "Course" });
    await userEvent.click(field);
    const search = document.querySelector<HTMLInputElement>("input[type=search], input[role=combobox], input[placeholder=Search]")!;
    await userEvent.fill(search, "QUI-132");
    await expect.element(screen.getByRole("option", { name: "Organic chemistry" })).toBeVisible();
    expect(asked).toContain("QUI-132");
  });
});

describe("a button with an address", () => {
  it("is opened with the link the page gives, the one of the browser otherwise", async () => {
    const RouterLink = ({ children, ...rest }: AnchorHTMLAttributes<HTMLAnchorElement>) => (
      <a data-router="" {...rest}>
        {children}
      </a>
    );
    const screen = await render(
      <KampusThemeProvider link={RouterLink}>
        <Button href="/courses">Courses</Button>
      </KampusThemeProvider>,
    );
    const link = screen.getByRole("link", { name: "Courses" });
    await expect.element(link).toHaveAttribute("href", "/courses");
    await expect.element(link).toHaveAttribute("data-router");
    const plain = await render(
      <KampusThemeProvider>
        <Button href="/account">Account</Button>
      </KampusThemeProvider>,
    );
    await expect.element(plain.getByRole("link", { name: "Account" })).not.toHaveAttribute("data-router");
  });
});

describe("lists to choose one from, in groups", () => {
  it("list the options of a group under its name", async () => {
    const screen = await themed(
      <SelectField
        label="Kind"
        options={[
          { value: "a", label: "Art", group: "Humanities" },
          { value: "m", label: "Maths", group: "Sciences" },
        ]}
      />,
    );
    await userEvent.click(screen.getByRole("combobox", { name: "Kind" }));
    await expect.element(screen.getByText("Sciences")).toBeVisible();
    await expect.element(screen.getByRole("option", { name: "Maths" })).toBeVisible();
  });
});

describe("buttons", () => {
  it("cannot be pressed twice while busy", async () => {
    let pressed = 0;
    const screen = await themed(
      <Button variant="filled" busy onClick={() => (pressed += 1)}>
        Saving
      </Button>,
    );
    const button = screen.getByRole("button").element() as HTMLButtonElement;
    expect(button.disabled).toBe(true);
    expect(button.getAttribute("aria-busy")).toBe("true");
    expect(pressed).toBe(0);
  });

  it("follow the theme of a scope", async () => {
    const theme: ScopeTheme = { ...DIDACTIKA, tokens: { radius: 0 }, light: { ...DIDACTIKA.light, primary: "#1d4ed8" } };
    const screen = await themed(<Button variant="filled">Save</Button>, theme);
    const style = getComputedStyle(screen.getByRole("button").element());
    expect(style.backgroundColor).toBe("rgb(29, 78, 216)");
    expect(style.borderTopLeftRadius).toBe("0px");
  });

  it("group under a name", async () => {
    const screen = await themed(
      <ButtonGroup label="View" connected>
        <Button>List</Button>
        <Button>Grid</Button>
      </ButtonGroup>,
    );
    expect(screen.getByRole("group", { name: "View" }).element()).toBeTruthy();
  });
});

describe("the confirm dialog", () => {
  it("asks before acting and closes without acting", async () => {
    let deleted = 0;
    function Page() {
      const [open, setOpen] = useState(true);
      return (
        <ConfirmDialog
          open={open}
          title="Delete the course?"
          confirmLabel="Delete"
          cancelLabel="Cancel"
          onConfirm={() => (deleted += 1)}
          onClose={() => setOpen(false)}
        >
          Its activities and grades are deleted too.
        </ConfirmDialog>
      );
    }
    const screen = await themed(<Page />);
    const dialog = screen.getByRole("dialog", { name: "Delete the course?" });
    expect(dialog.element()).toBeTruthy();
    await userEvent.click(screen.getByRole("button", { name: "Delete" }));
    expect(deleted).toBe(1);
    await userEvent.keyboard("{Escape}");
    await expect.poll(() => document.querySelector("[role=dialog]")).toBeNull();
  });
});

describe("toasts", () => {
  it("announce a result politely and close with their button", async () => {
    function Page() {
      const toast = useToast();
      return <Button onClick={() => toast("Saved", "success")}>Save</Button>;
    }
    const screen = await themed(
      <ToastProvider closeLabel="Dismiss">
        <Page />
      </ToastProvider>,
    );
    await userEvent.click(screen.getByRole("button", { name: "Save" }));
    const status = screen.getByRole("status").filter({ hasText: "Saved" });
    await expect.element(status).toBeVisible();
    expect(status.element().getAttribute("aria-live")).toBe("polite");
    await userEvent.click(screen.getByRole("button", { name: "Dismiss" }));
    await expect.poll(() => document.body.textContent?.includes("Saved")).toBe(false);
  });

  it("told together are closed one by one", async () => {
    function Page() {
      const toast = useToast();
      return (
        <Button
          onClick={() => {
            toast("The course was copied", "success");
            toast("The connection is slow", "warning");
          }}
        >
          Copy
        </Button>
      );
    }
    const screen = await themed(
      <ToastProvider closeLabel="Dismiss">
        <Page />
      </ToastProvider>,
    );
    await userEvent.click(screen.getByRole("button", { name: "Copy" }));
    const copied = screen.getByRole("status").filter({ hasText: "The course was copied" });
    await userEvent.click(copied.getByRole("button", { name: "Dismiss" }));
    await expect.poll(() => document.body.textContent?.includes("The course was copied")).toBe(false);
    expect(document.body.textContent).toContain("The connection is slow");
  });

  it("stack at the right, an error read at once, and leave by themselves", async () => {
    function Page() {
      const toast = useToast();
      return (
        <Button
          onClick={() => {
            toast("Saved", "success");
            toast("Not saved", "danger");
          }}
        >
          Save
        </Button>
      );
    }
    const screen = await themed(
      <ToastProvider closeLabel="Dismiss" lifetime={300}>
        <Page />
      </ToastProvider>,
    );
    await userEvent.click(screen.getByRole("button", { name: "Save" }));
    const error = screen.getByRole("alert").filter({ hasText: "Not saved" });
    await expect.element(error).toBeVisible();
    expect(error.element().getAttribute("aria-live")).toBe("assertive");
    const saved = screen.getByRole("status").filter({ hasText: "Saved" }).element().getBoundingClientRect();
    expect(saved.right).toBeGreaterThan(window.innerWidth - 40);
    await expect.poll(() => document.body.textContent?.includes("Saved"), { timeout: 3000 }).toBe(false);
  });
});

describe("the bar of changes", () => {
  it("floats at the foot of the page while there are changes, and saves or discards them", async () => {
    const done: string[] = [];
    function Page() {
      const [open, setOpen] = useState(false);
      return (
        <>
          <Button onClick={() => setOpen(true)}>Change</Button>
          <ChangesBar
            open={open}
            label="Profile"
            message="2 unsaved changes"
            saveLabel="Save"
            discardLabel="Discard"
            onSave={() => done.push("save")}
            onDiscard={() => {
              done.push("discard");
              setOpen(false);
            }}
          />
        </>
      );
    }
    const screen = await themed(<Page />);
    expect(document.body.textContent).not.toContain("2 unsaved changes");
    await userEvent.click(screen.getByRole("button", { name: "Change" }));
    const bar = screen.getByRole("region", { name: "Profile" });
    await expect.element(bar).toBeVisible();
    expect(bar.element().textContent).toContain("2 unsaved changes");
    expect(bar.element().getBoundingClientRect().bottom).toBeGreaterThan(window.innerHeight - 60);
    await userEvent.click(bar.getByRole("button", { name: "Save" }));
    await userEvent.click(bar.getByRole("button", { name: "Discard" }));
    expect(done).toEqual(["save", "discard"]);
    await expect.poll(() => document.body.textContent?.includes("2 unsaved changes")).toBe(false);
    expect(await violations()).toEqual([]);
  });
});

describe("icons", () => {
  it("draw a Material Symbol by name, hidden unless labelled, and follow the overrides of a theme", async () => {
    const screen = await themed(
      <p>
        <Icon name="delete" /> <Icon name="edit" label="Edit" />
      </p>,
    );
    const bin = document.querySelector("[data-icon=delete]")!;
    expect(bin.querySelector("svg")).not.toBeNull();
    expect(bin.getAttribute("aria-hidden")).toBe("true");
    expect(screen.getByRole("img", { name: "Edit" }).element()).toBeTruthy();

    overrideIcons({ delete: "/brand/bin.svg", edit: "javascript:alert(1)" });
    await expect.poll(() => document.querySelector("[data-icon=delete] svg")).toBeNull();
    expect(getComputedStyle(document.querySelector("[data-icon=delete]")!).maskImage).toContain("/brand/bin.svg");
    expect(document.querySelector("[data-icon=edit] svg"), "only addresses of images are taken").not.toBeNull();
    overrideIcons();
    await expect.poll(() => document.querySelector("[data-icon=delete] svg")).not.toBeNull();
  });
});

describe("accessibility", () => {
  for (const scheme of ["light", "dark"] as const) {
    it(`a page of every component has no WCAG 2.2 AA violations in the ${scheme} scheme`, async () => {
      document.documentElement.dataset["theme"] = scheme;
      await themed(
        <>
          <h1>Components</h1>
          <form>
            <TextField name="name" label="Name" hint="As it appears on your certificate" required />
            <TextField name="code" label="Code" error="The code has expired" />
            <SelectField name="language" label="Language" options={[{ value: "en", label: "English" }]} />
          </form>
          <ButtonGroup label="Actions">
            <Button variant="filled">Save</Button>
            <Button variant="tonal">Save a draft</Button>
            <Button variant="elevated">Preview</Button>
            <Button variant="outlined">Cancel</Button>
            <Button variant="text">More</Button>
            <Button variant="filled" tone="danger" icon="delete">
              Delete
            </Button>
            <Button variant="outlined" tone="success">
              Start
            </Button>
            <Button variant="filled" disabled>
              Unavailable
            </Button>
          </ButtonGroup>
          <p>
            <StatusBadge tone="success" label="Done" /> <StatusBadge tone="warning" label="Due tomorrow" />{" "}
            <StatusBadge tone="danger" label="Failed" /> <StatusBadge label="12" />
          </p>
          <Loading label="Loading grades" /> <Loading contained label="Saving" />
          <p>
            <Icon name="info" /> <Icon name="delete" label="Delete" />
          </p>
        </>,
      );
      expect(await violations()).toEqual([]);
    });
  }
});
