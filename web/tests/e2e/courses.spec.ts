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

/**
 * The catalogue and a course as those who run them change them: a category and a course from their creation to their
 * deletion, who takes part and for how long, a group with its people, and the grades as a learner sees them and as they
 * are exported.
 */

import { expect } from "@playwright/test";
import fs from "node:fs";

import { test } from "./fixtures";
import { change, courseTab, enrol, expectAccessible, firstCourse, reachable, read, remove, self, SOON, stamp, t as inEnglish, tAccount as t, wayInto } from "./support";

/** A category as the API tells it. */
interface Category {
  readonly id: string;
  readonly name: string;
  readonly parent: string | null;
  readonly visibility: { readonly mode: string };
}

test("a category is created under another, renamed, hidden, moved to the top and deleted once it is empty", async ({ page, undo }) => {
  test.setTimeout(90_000);
  const { campus } = await self(page);
  const word = stamp();
  const [upper, lower] = [`E2E upper ${word}`, `E2E lower ${word}`];
  const made = new Set<string>();
  undo(async () => {
    // The one under the other goes first, wherever it ended.
    for (const id of [...made].reverse()) await remove(page, `/courses/categories/${id}`);
  });
  const category = (id: string) => read<Category>(page, `/courses/categories/${id}`);
  const chosen = () => new URL(page.url()).searchParams.get("category")!;

  await page.goto("/admin/courses");
  await page.getByRole("button", { name: t("admin.courses.category.new"), exact: true }).click();
  const creating = page.getByRole("dialog", { name: t("admin.courses.category.new"), exact: true });
  await creating.getByRole("textbox", { name: t("admin.courses.field.name") }).fill(upper);
  await creating.getByRole("button", { name: t("admin.courses.create") }).click();
  await expect(page.getByRole("heading", { level: 2, name: upper })).toBeVisible(SOON);
  const top = chosen();
  made.add(top);

  await page.getByRole("button", { name: t("admin.courses.category.new.under") }).click();
  const under = page.getByRole("dialog", { name: t("admin.courses.category.new.under") });
  await under.getByRole("textbox", { name: t("admin.courses.field.name") }).fill(lower);
  await under.getByRole("button", { name: t("admin.courses.create") }).click();
  await expect(page.getByRole("heading", { level: 2, name: lower })).toBeVisible(SOON);
  const child = chosen();
  made.add(child);
  expect((await category(child)).parent).toBe(top);

  await test.step("one that holds another is not deleted", async () => {
    await page.goto(`/admin/courses/categories/${top}`);
    await page.getByRole("button", { name: t("admin.courses.category.delete") }).click();
    await page.getByRole("dialog", { name: t("admin.courses.delete.title", { name: upper }) }).getByRole("button", { name: t("admin.courses.category.delete") }).click();
    await expect(page.getByText(t("admin.courses.category.not_empty"))).toBeVisible(SOON);
  });

  await test.step("the one under it is renamed, hidden and moved to the top", async () => {
    await page.goto(`/admin/courses/categories/${child}`);
    await page.getByRole("textbox", { name: t("admin.courses.field.name") }).fill(`${lower} bis`);
    await page.getByRole("switch", { name: t("admin.courses.field.category.shown") }).click();
    await page.getByRole("button", { name: t("admin.save") }).click();
    await expect(page.getByRole("heading", { level: 1, name: `${lower} bis` })).toBeVisible(SOON);
    expect((await category(child)).visibility.mode).toBe("hidden");
    await page.getByRole("button", { name: t("admin.courses.category.move"), exact: true }).click();
    const moving = page.getByRole("dialog");
    await moving.getByRole("button", { name: t("admin.courses.top") }).click();
    await moving.getByRole("button", { name: t("admin.courses.move.do") }).click();
    await expect.poll(async () => (await category(child)).parent, SOON).toBeNull();
  });

  await test.step("an empty one is deleted", async () => {
    await page.getByRole("button", { name: t("admin.courses.category.delete") }).click();
    await page.getByRole("dialog", { name: t("admin.courses.delete.title", { name: `${lower} bis` }) }).getByRole("button", { name: t("admin.courses.category.delete") }).click();
    await expect(page).toHaveURL(/\/admin\/courses$/, SOON);
    expect((await page.request.get(`/api/v1/courses/categories/${child}`)).status()).toBe(404);
    expect((await read<readonly Category[]>(page, `/courses/campuses/${campus}/categories`)).some((one) => one.id === top)).toBe(true);
  });
});

test("a course is created as a draft, given its dates, a field and how its content is presented, published, and deleted after thinking twice", async ({ page, undo }) => {
  test.setTimeout(120_000);
  const { campus } = await self(page);
  const word = stamp();
  const name = `E2E course ${word}`;
  type Course = { readonly state: string; readonly starts_at: string | null; readonly version: number; readonly scope: string; readonly category: string };
  let id = "";
  const course = () => read<Course>(page, `/courses/courses/${id}`);
  undo(async () => {
    // A course goes at the end of its grace period, so the test leaves it waiting for its deletion.
    if (id && (await course()).state !== "deletion_scheduled") await change(page, "PUT", `/courses/courses/${id}/state`, { to: "deletion_scheduled" }, { "If-Match": `"${(await course()).version}"` });
  });
  const field = await change<{ readonly id: string }>(page, "POST", `/customise/scopes/${campus}/fields`, { kind: "courses.course", type: "text", code: `e2e_${word}`, name: `E2E field ${word}` });
  undo(() => change(page, "DELETE", `/customise/fields/${field.id}`));
  const [category] = await read<readonly Category[]>(page, `/courses/campuses/${campus}/categories`);

  await page.goto(`/admin/courses?category=${category!.id}`);
  await page.getByRole("button", { name: t("admin.courses.course.new") }).click();
  const creating = page.getByRole("dialog", { name: t("admin.courses.course.new") });
  await creating.getByRole("textbox", { name: t("admin.courses.field.full_name") }).fill(name);
  await creating.getByRole("textbox", { name: t("admin.courses.field.short_name") }).fill(`E2E-${word}`);
  await creating.getByRole("button", { name: t("admin.courses.create") }).click();
  await expect(page.getByRole("link", { name, exact: true })).toBeVisible(SOON);
  await expect(page).toHaveURL(/\/courses\/[0-9a-f-]+\/settings$/);
  id = page.url().split("/").at(-2)!;
  expect((await course()).state).toBe("draft");

  await page.getByLabel(t("admin.courses.field.starts_at")).fill("2030-02-04");
  await page.getByRole("textbox", { name: `E2E field ${word}` }).fill("Building 3");
  await page.getByRole("button", { name: t("admin.courses.save"), exact: true }).click();
  await expect(page.getByText(t("admin.courses.saved"))).toBeVisible(SOON);
  await page.reload();
  await expect(page.getByRole("textbox", { name: `E2E field ${word}` })).toHaveValue("Building 3");
  expect((await course()).starts_at).toContain("2030-02-0");

  await test.step("how its content is presented is its own choice, or the one of the campus again", async () => {
    await page.goto(`/courses/${id}/settings?tab=settings`);
    const outline = async () => (await read<readonly { readonly key: string; readonly origin: { readonly scope?: string } }[]>(page, `/settings/scopes/${(await course()).scope}`)).find((setting) => setting.key === "courses.outline")!.origin.scope;
    const { scope } = await course();
    const row = page.getByRole("group", { name: t("courses.setting.outline") });
    await row.getByRole("combobox").click();
    await page.getByRole("option").last().click();
    if (await page.getByRole("button", { name: t("admin.save") }).isVisible()) {
      await page.getByRole("button", { name: t("admin.save") }).click();
      await expect.poll(outline, SOON).toBe(scope);
      await row.getByRole("button", { name: t("admin.actions.of", { name: t("courses.setting.outline") }) }).click();
      await page.getByRole("menuitem", { name: t("admin.reset") }).click();
      await expect.poll(outline, SOON).not.toBe(scope);
    }
  });

  await page.goto(`/courses/${id}/settings`);
  await page.getByRole("button", { name: t("admin.courses.state.to.published") }).click();
  await expect(page.getByText(t("admin.courses.state.published"), { exact: true })).toBeVisible(SOON);
  await courseTab(page, "itself").click();
  await expect(page.getByRole("heading", { level: 1, name })).toBeVisible(SOON);

  await test.step("a course to be deleted can be kept until its day", async () => {
    await page.goto(`/courses/${id}/settings`);
    const deletion = async () => {
      await page.getByRole("button", { name: t("admin.courses.state.to.deletion_scheduled"), exact: true }).click();
      await page.getByRole("dialog", { name: t("admin.courses.delete.title", { name }) }).getByRole("button", { name: t("admin.courses.state.to.deletion_scheduled"), exact: true }).click();
      await expect.poll(async () => (await course()).state, SOON).toBe("deletion_scheduled");
    };
    await deletion();
    await page.getByRole("button", { name: t("admin.courses.keep") }).click();
    await expect.poll(async () => (await course()).state, SOON).toBe("draft");
    await expect(page.getByRole("button", { name: t("admin.courses.keep") })).toBeHidden(SOON);
    await deletion();
  });
});

test("somebody who takes part in a course is suspended, comes back, and is given a last day", async ({ page, undo, person }) => {
  test.setTimeout(120_000);
  const somebody = await person("Nora");
  const course = await firstCourse(page);
  const way = await wayInto(page, undo, course, { name: `E2E way ${stamp()}` });
  await enrol(page, way, [somebody.id]);
  type Taking = { readonly account: string; readonly instance: string; readonly status: string; readonly ends_at: string | null };
  const taking = async () => (await read<readonly Taking[]>(page, `/enrol/courses/${course}/participants`)).find((one) => one.account === somebody.id && one.instance === way)!;
  // A way in of its own shows whether somebody is in: it is offered to whoever is not.
  await wayInto(page, undo, course, { name: `E2E door ${stamp()}`, method: "self" });
  const door = somebody.page.getByRole("region", { name: inEnglish("door.title") });
  const seen = async (outside: boolean) => {
    await somebody.page.goto(`/courses/${course}`);
    await expect(somebody.page.getByRole("heading", { level: 1 }).first()).toBeVisible(SOON);
    await expect(door).toBeVisible({ ...SOON, visible: outside });
  };
  await page.goto(`/courses/${course}/participants`);
  await page.getByLabel(t("participants.search")).fill(somebody.name);
  // Of whoever has not come in since visits are counted, the list says so, and when they were in once they were.
  const row = page.getByRole("row").filter({ hasText: somebody.name });
  const never = new RegExp(t("participants.last.none", { date: "" }));
  await expect(row).toContainText(never, SOON);
  await seen(false);
  type Visits = { readonly visits: readonly { readonly account: string }[] };
  await expect.poll(async () => (await read<Visits>(page, `/activities/courses/${course}/last-visits?account=${somebody.id}`)).visits.length, SOON).toBe(1);
  await page.reload();
  await expect(row).toBeVisible(SOON);
  await expect(row).not.toContainText(never);
  await page.getByRole("checkbox", { name: t("participants.choose.one", { name: somebody.name }) }).check();
  await page.getByRole("button", { name: t("participants.suspend"), exact: true }).click();
  await expect.poll(async () => (await taking()).status, SOON).toBe("suspended");
  await seen(true);

  await page.getByRole("button", { name: t("participants.edit.of", { name: somebody.name }) }).click();
  const editing = page.getByRole("dialog", { name: t("participants.edit.title", { name: somebody.name }) });
  await editing.getByRole("switch", { name: t("participants.edit.active") }).check();
  await editing.getByLabel(t("participants.edit.ends")).fill("2035-06-30");
  await editing.getByRole("button", { name: t("participants.save") }).click();
  await expect(editing).toBeHidden(SOON);
  expect((await taking()).status).toBe("active");
  expect((await taking()).ends_at).toContain("2035-0");
  await seen(false);
});

test("a course takes the people of a group of the campus, and those who join it later", async ({ page, undo, person }) => {
  test.setTimeout(120_000);
  const { campus } = await self(page);
  const groups = await read<readonly { readonly id: string; readonly code: string; readonly name: string }[]>(page, `/users/scopes/${campus}/system-groups`);
  test.skip(!groups.length, "the campus has no group");
  const group = groups.find((one) => one.name.startsWith("E2E")) ?? groups[0]!;
  const [first, later] = [await person("Nora"), await person("Pablo")];
  const joins = async (account: string) => {
    undo(() => change(page, "DELETE", `/users/system-groups/${group.id}/members/${account}`));
    await change(page, "PUT", `/users/system-groups/${group.id}/members/${account}`);
  };
  const course = await firstCourse(page);
  const name = `E2E group way ${stamp()}`;
  const ways = async () => (await read<readonly { readonly id: string; readonly name: string }[]>(page, `/enrol/courses/${course}/enrolment-instances`)).filter((way) => way.name === name);
  const people = async () => {
    const [way] = await ways();
    return (await read<readonly { readonly account: string; readonly instance: string }[]>(page, `/enrol/courses/${course}/participants`)).filter((one) => one.instance === way?.id).map((one) => one.account);
  };
  undo(async () => {
    for (const way of await ways()) await remove(page, `/enrol/enrolment-instances/${way.id}`);
  });
  await joins(first.id);

  await page.goto(`/courses/${course}/participants?tab=methods`);
  await page.getByRole("button", { name: t("participants.method.add") }).click();
  const adding = page.getByRole("dialog", { name: t("participants.method.add") });
  await adding.getByRole("radio", { name: t("participants.method.system_group") }).check();
  await adding.getByRole("textbox", { name: t("participants.method.name") }).fill(name);
  await adding.getByRole("combobox", { name: t("participants.method.source") }).click();
  await page.getByRole("option", { name: group.name, exact: true }).click();
  await adding.getByRole("button", { name: t("participants.method.create") }).click();
  await expect(adding).toBeHidden(SOON);
  const sync = page.getByRole("list", { name: t("participants.methods") }).getByRole("listitem").filter({ hasText: name }).getByRole("button", { name: t("participants.method.sync") });
  await sync.click();
  await expect.poll(people, SOON).toContain(first.id);

  await joins(later.id);
  await sync.click();
  await expect(page.getByText(t("participants.method.synced")).last()).toBeVisible(SOON);
  await expect.poll(people, SOON).toContain(later.id);
});

test("somebody of the course is put in a group from its card and taken out", async ({ page, undo, person }) => {
  const somebody = await person("Nora");
  const course = await firstCourse(page);
  const word = stamp();
  await enrol(page, await wayInto(page, undo, course, { name: `E2E way ${word}` }), [somebody.id]);
  const group = await change<{ readonly id: string }>(page, "POST", `/courses/courses/${course}/groups`, { name: `E2E group ${word}` });
  undo(() => remove(page, `/courses/groups/${group.id}`));
  const members = async () => (await read<readonly { readonly account: string }[]>(page, `/courses/groups/${group.id}/members`)).map((one) => one.account);
  await page.goto(`/courses/${course}/participants?tab=groups`);
  const card = page.getByRole("region", { name: `E2E group ${word}` });
  await card.getByRole("button", { name: t("participants.groups.add.to", { name: `E2E group ${word}` }) }).click();
  const adding = page.getByRole("dialog", { name: t("participants.groups.add.to", { name: `E2E group ${word}` }) });
  await adding.getByRole("searchbox", { name: t("participants.search") }).fill(somebody.name);
  await adding.getByRole("checkbox", { name: somebody.name }).check();
  await expectAccessible(page);
  await adding.getByRole("button", { name: t("participants.groups.add.do", { n: 1 }) }).click();
  await expect(adding).toBeHidden(SOON);
  await expect.poll(members, SOON).toEqual([somebody.id]);
  await card.getByLabel(t("participants.groups.members.of", { name: `E2E group ${word}` })).getByRole("img", { name: t("list.remove.of", { name: somebody.name }) }).click();
  await expect.poll(members, SOON).toEqual([]);
});

test("a group and a set are renamed from their cards, and deleting the set leaves the group", async ({ page, undo }) => {
  const course = await firstCourse(page);
  const word = stamp();
  type Named = { readonly id: string; readonly name: string; readonly visibility?: string };
  const group = await change<Named>(page, "POST", `/courses/courses/${course}/groups`, { name: `E2E group ${word}` });
  const listed = async (kind: "groups" | "group-sets") => (await read<readonly Named[]>(page, `/courses/courses/${course}/${kind}`)).filter((one) => one.name.endsWith(word));
  undo(async () => {
    if ((await listed("groups")).length) await remove(page, `/courses/groups/${group.id}`);
  });
  const set = await change<Named>(page, "POST", `/courses/courses/${course}/group-sets`, { name: `E2E set ${word}` });
  undo(async () => {
    if ((await listed("group-sets")).length) await change(page, "DELETE", `/courses/group-sets/${set.id}`);
  });
  await page.goto(`/courses/${course}/participants?tab=groups`);
  const choose = async (name: string, action: string) => {
    await page.getByRole("button", { name: t("builder.actions.of", { name }) }).click();
    await page.getByRole("menuitem", { name: t(action) }).click();
  };

  await choose(`E2E group ${word}`, "participants.groups.edit");
  const editing = page.getByRole("dialog", { name: t("participants.groups.edit.of", { name: `E2E group ${word}` }) });
  await editing.getByRole("textbox", { name: t("participants.groups.name") }).fill(`E2E team ${word}`);
  await editing.getByRole("combobox", { name: t("participants.groups.visibility") }).click();
  await page.getByRole("option", { name: t("participants.groups.visibility.members") }).click();
  await expectAccessible(page);
  await editing.getByRole("button", { name: t("participants.groups.save") }).click();
  await expect(page.getByRole("region", { name: `E2E team ${word}` })).toBeVisible(SOON);
  expect(await listed("groups")).toMatchObject([{ id: group.id, name: `E2E team ${word}`, visibility: "members" }]);

  await choose(`E2E set ${word}`, "participants.sets.edit");
  const naming = page.getByRole("dialog", { name: t("participants.sets.edit.of", { name: `E2E set ${word}` }) });
  await naming.getByRole("textbox", { name: t("participants.groups.name") }).fill(`E2E teams ${word}`);
  await naming.getByRole("button", { name: t("participants.groups.save") }).click();
  await expect(page.getByRole("region", { name: `E2E teams ${word}` })).toBeVisible(SOON);

  await choose(`E2E teams ${word}`, "participants.sets.delete");
  await page.getByRole("dialog").getByRole("button", { name: t("participants.sets.delete") }).click();
  await expect(page.getByRole("region", { name: `E2E teams ${word}` })).toBeHidden(SOON);
  await expect(page.getByRole("region", { name: `E2E team ${word}` })).toBeVisible();
  await choose(`E2E team ${word}`, "participants.groups.delete");
  await page.getByRole("dialog").getByRole("button", { name: t("participants.groups.delete") }).click();
  await expect.poll(() => listed("groups"), SOON).toEqual([]);
  await expect(page.getByRole("region", { name: `E2E team ${word}` })).toBeHidden(SOON);
});

test("a learner sees their own grade in the course, and whoever grades takes the gradebook away in a file", async ({ page, undo, person }) => {
  test.setTimeout(120_000);
  const somebody = await person("Nora");
  const course = await firstCourse(page);
  const word = stamp();
  const title = `E2E essay ${word}`;
  await enrol(page, await wayInto(page, undo, course, { name: `E2E way ${word}` }), [somebody.id]);
  const record = await change<{ readonly id: string }>(page, "POST", `/records/courses/${course}/records/items`, { title, grade_type: "value", min: "0", max: "10" });
  undo(() => remove(page, `/records/records/${record.id}`));
  await change(page, "PUT", `/records/records/${record.id}/grades`, { grades: [{ account: somebody.id, raw: 8.5 }] });

  await somebody.page.goto(`/courses/${course}`);
  const own = somebody.page.getByRole("listitem").filter({ hasText: title }).or(somebody.page.getByRole("row").filter({ hasText: title })).first();
  await expect(own).toContainText("8.5", SOON);

  await page.goto(`/courses/${course}/grades?tab=exports`);
  const newest = async () => (await read<readonly { readonly id: string; readonly state: string }[]>(page, `/records/courses/${course}/exports`))[0];
  const before = (await newest())?.id;
  await page.getByRole("button", { name: t("grades.export.ask") }).click();
  await expect(page.getByText(t("grades.export.asked"))).toBeVisible(SOON);
  await expect.poll(async () => { const { id, state } = (await newest())!; return id !== before && state; }, { timeout: 40_000 }).toBe("completed");
  await page.reload();
  const ready = page.getByRole("list", { name: t("grades.exports") }).getByRole("listitem").first().getByRole("button", { name: t("grades.export.download") });
  await page.route(/\/files\/content\//, async (route) => route.fulfill({ response: await route.fetch({ url: reachable(page, route.request().url()) }) }));
  const taken = page.waitForEvent("download");
  await ready.click();
  const file = await taken;
  const text = fs.readFileSync(await file.path(), "utf8");
  expect(text).toContain(title);
  expect(text.split("\n").find((line) => line.includes(somebody.name))).toMatch(/8[.,]5/);
});

test("a course shows only its door to whoever does not take part in it, and its content once it is open to guests", async ({ page, undo, person }) => {
  test.setTimeout(120_000);
  const course = await firstCourse(page);
  const word = stamp();
  const { page: outside } = await person("Vera");
  await outside.goto(`/courses/${course}`);
  const door = outside.getByRole("region", { name: inEnglish("door.title") });
  await expect(door.getByText(inEnglish("door.lead"))).toBeVisible(SOON);
  await expect(outside.getByRole("region", { name: inEnglish("course.tab.content") })).toHaveCount(0);
  await expectAccessible(outside);

  type Way = { readonly id: string; readonly name: string };
  const mine = async () => (await read<readonly Way[]>(page, `/enrol/courses/${course}/enrolment-instances`)).filter((way) => way.name === `E2E guests ${word}`);
  undo(async () => {
    for (const { id } of await mine()) await remove(page, `/enrol/enrolment-instances/${id}`);
  });
  await page.goto(`/courses/${course}/participants?tab=methods`);
  await page.getByRole("button", { name: t("participants.method.add") }).click();
  const adding = page.getByRole("dialog", { name: t("participants.method.add") });
  await adding.getByRole("radio", { name: t("participants.method.guest") }).check();
  await adding.getByRole("textbox", { name: t("participants.method.name") }).fill(`E2E guests ${word}`);
  await adding.getByRole("button", { name: t("participants.method.create") }).click();
  await expect(adding).toBeHidden(SOON);
  await expect.poll(async () => (await mine()).length, SOON).toBe(1);

  await outside.reload();
  await expect(door.getByText(inEnglish("door.guest.reading"))).toBeVisible(SOON);
  await expect(outside.getByRole("region", { name: inEnglish("course.tab.content") })).toBeVisible(SOON);
  await expectAccessible(outside);
});
