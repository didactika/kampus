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
// @package   web/tests
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

/** A forum: its discussions, the answers of those of the course, where each person left them, and how it is kept in order. */

import { expect, type Page } from "@playwright/test";

import { test } from "./fixtures";
import { created, type Somebody, takeAway } from "./people";
import { furnished } from "./section";
import { change, enrol, expectAccessible, read, stamp, t, tAccount, wayInto } from "./support";

type Undo = (what: () => Promise<unknown>) => void;

/** Two people who learn in a course with a forum of a kind. */
async function talking(page: Page, browser: Parameters<typeof created>[1], undo: Undo, settings: object) {
  const { course, name, add, address } = await furnished(page, undo);
  const people = await Promise.all(["Lea", "Max"].map((who) => created(page, browser, `${who}${stamp()}`)));
  for (const one of people) undo(() => takeAway(page, one.email));
  await enrol(page, await wayInto(page, undo, course, { name }), people.map(({ id }) => id));
  const module = await add("activity_forum", `Doubts ${name}`, settings);
  const [lea, max] = people as [Somebody, Somebody];
  return { lea, max, course, module, forum: address(module) };
}

/** Lets nobody take back what they write in a course, so people are told of it without waiting. */
async function toldAtOnce(page: Page, undo: Undo, course: string) {
  const { scope } = await read<{ readonly scope: string }>(page, `/courses/courses/${course}`);
  const setting = `/settings/scopes/${scope}/activity_forum.edit_minutes`;
  await change(page, "PUT", setting, { value: 0 }, { "If-Match": '"0"' });
  undo(() => change(page, "DELETE", setting));
}

/** Starts a discussion with the routes; its id. */
const started = async (page: Page, module: string, title: string) => (await change<readonly string[]>(page, "POST", `/activity_forum/forums/${module}/discussions`, { title, body: `<p>About ${title}</p>` }))[0]!;

/** Answers with the routes; the id of the message. */
const answered = async (page: Page, discussion: string, text: string, parent?: string) => (await change<{ readonly id: string }>(page, "POST", `/activity_forum/discussions/${discussion}/messages`, { body: `<p>${text}</p>`, parent })).id;

/** Chooses an action of a menu, by its name. */
async function choose(page: Page, menu: string, action: string) {
  await page.getByRole("button", { name: menu, exact: true }).click();
  await page.getByRole("menuitem", { name: action, exact: true }).click();
}

/** The message with a text. */
const saying = (page: Page, text: string) => page.getByRole("article").filter({ hasText: text });

test("somebody starts a discussion, another answers a message of it, and each finds what is new", async ({ page, browser, undo }) => {
  const { lea, max, forum } = await talking(page, browser, undo, { about: "<p>Ask here whatever you need.</p>" });
  const learner = lea.page;
  await learner.goto(forum);
  await expect(learner.getByText("Ask here whatever you need.")).toBeVisible();
  await expect(learner.getByText(t("activity_forum.none.discussions"))).toBeVisible();
  await learner.getByRole("button", { name: t("activity_forum.start.discussions") }).first().click();
  const publish = learner.getByRole("button", { name: t("activity_forum.publish") });
  await expect(publish, "it needs a title and a text").toBeDisabled();
  await learner.getByRole("textbox", { name: t("activity_forum.title") }).fill("The trip");
  await learner.getByRole("textbox", { name: t("activity_forum.text") }).fill("When do we leave?");
  await expectAccessible(learner);
  await publish.click();
  await expect(learner.getByRole("heading", { name: "The trip" })).toBeVisible();

  await max.page.goto(forum);
  await expect(max.page.getByText(t("activity_forum.unread", { n: 1 }))).toBeVisible();
  await expectAccessible(max.page);
  await max.page.getByRole("link", { name: "The trip" }).click();
  await max.page.getByRole("button", { name: t("activity_forum.answer.own"), exact: true }).click();
  await max.page.getByRole("textbox", { name: t("activity_forum.answer.own") }).fill("On Friday.");
  await max.page.getByRole("button", { name: t("activity_forum.send") }).click();
  await expect(saying(max.page, "On Friday.")).toBeVisible();

  await learner.reload();
  const friday = saying(learner, "On Friday.");
  await expect(friday.getByText(t("activity_forum.new"), { exact: true })).toBeVisible();
  await friday.getByRole("button", { name: t("activity_forum.answer.to", { name: max.name }) }).click();
  await learner.getByRole("textbox", { name: t("activity_forum.answer.to", { name: max.name }) }).fill("Thank you!");
  await learner.getByRole("button", { name: t("activity_forum.cancel") }).click();
  await expect(learner.getByRole("dialog"), "what is written is not lost without saying so").toContainText(t("activity_forum.discard.title"));
  await expectAccessible(learner);
  await learner.getByRole("button", { name: t("activity_forum.discard.stay") }).click();
  await learner.getByRole("button", { name: t("activity_forum.send") }).click();
  await expect(saying(learner, "Thank you!")).toBeVisible();
  await expectAccessible(learner);

  await learner.getByRole("link", { name: t("activity_forum.back") }).click();
  await expect(learner.getByText(t("activity_forum.answers", { n: 2 }))).toBeVisible();
  await expect(learner.getByText(t("activity_forum.unread", { n: 1 })), "what was shown is read").toHaveCount(0);
  await learner.getByRole("searchbox", { name: t("activity_forum.search") }).fill("friday");
  await expect(learner.getByText(t("activity_forum.found", { n: 1 }))).toBeVisible();
  await learner.getByRole("list", { name: t("activity_forum.found.list") }).getByRole("link", { name: "The trip" }).click();
  await expect(saying(learner, "On Friday.")).toBeInViewport();
});

test("the answers to a question are read after answering it", async ({ page, browser, undo }) => {
  const { lea, max, module, forum } = await talking(page, browser, undo, { kind: "questions" });
  const question = await started(page, module.id, "Why is the sky blue?");
  await answered(lea.page, question, "Because of the light.");

  const learner = max.page;
  await learner.goto(forum);
  await expect(learner.getByText(t("activity_forum.answer.first.short"))).toBeVisible();
  await learner.getByRole("link", { name: "Why is the sky blue?" }).click();
  await expect(learner.getByText(t("activity_forum.answer.first"))).toBeVisible();
  await expect(learner.getByText("Because of the light.")).toHaveCount(0);
  await learner.getByRole("button", { name: t("activity_forum.answer.own"), exact: true }).click();
  await learner.getByRole("textbox", { name: t("activity_forum.answer.own") }).fill("It mirrors the sea.");
  await learner.getByRole("button", { name: t("activity_forum.send") }).click();
  await expect(saying(learner, "Because of the light.")).toBeVisible();
  await expect(saying(learner, "It mirrors the sea.")).toBeVisible();
});

test("a long discussion opens where it was left, and a link opens it at a message", async ({ page, browser, undo }) => {
  const { lea, max, module, forum } = await talking(page, browser, undo, {});
  const discussion = await started(page, module.id, "The exam");
  const messages: string[] = [];
  for (let n = 1; n <= 45; n += 1) messages.push(await answered(lea.page, discussion, `Answer number ${n}.`));
  await change(max.page, "POST", `/activity_forum/discussions/${discussion}/reading`, { through: messages[29] });

  const reader = max.page;
  await reader.goto(`${forum}?discussion=${discussion}`);
  await expect(reader.getByText(t("activity_forum.from.here"))).toBeInViewport();
  await expect(saying(reader, "Answer number 31.")).toBeInViewport();
  await expect(saying(reader, "Answer number 1.")).toHaveCount(0);
  await reader.getByRole("button", { name: t("activity_forum.earlier") }).click();
  await expect(saying(reader, "Answer number 20.")).toHaveCount(1);
  await expect(saying(reader, "Answer number 31."), "it stays where it was").toHaveCount(1);
  await expectAccessible(reader);

  await reader.goto(`${forum}?discussion=${discussion}&message=${messages[4]}`);
  await expect(saying(reader, "Answer number 5.")).toBeInViewport();
});

test("whoever teaches keeps the discussions in order", async ({ page, browser, undo }) => {
  const { lea, max, module, forum } = await talking(page, browser, undo, {});
  const first = await started(lea.page, module.id, "The first");
  await started(lea.page, module.id, "The second");
  await answered(max.page, first, "This is not said here.");

  await page.goto(`${forum}?discussion=${first}`);
  await choose(page, tAccount("activity_forum.message.actions", { name: max.name }), tAccount("activity_forum.edit"));
  await page.getByRole("textbox", { name: tAccount("activity_forum.edit") }).fill("Let us keep to the subject.");
  await page.getByRole("button", { name: tAccount("activity_forum.save"), exact: true }).click();
  await expect(saying(page, "Let us keep to the subject.")).toBeVisible();
  await choose(page, tAccount("activity_forum.message.actions", { name: max.name }), tAccount("activity_forum.versions"));
  const before = page.getByRole("dialog", { name: tAccount("activity_forum.versions.title") });
  await expect(before.getByText("This is not said here.")).toBeVisible();
  await expectAccessible(page);
  await before.getByRole("button", { name: tAccount("activity_forum.shut") }).click();

  await page.getByRole("button", { name: tAccount("activity_forum.answer.to", { name: max.name }) }).click();
  await page.getByRole("textbox", { name: tAccount("activity_forum.answer.to", { name: max.name }) }).fill("Come and see me.");
  await page.getByRole("checkbox", { name: tAccount("activity_forum.alone", { name: max.name }) }).check();
  await page.getByRole("button", { name: tAccount("activity_forum.send") }).click();
  await expect(saying(page, "Come and see me.")).toBeVisible();
  await lea.page.goto(`${forum}?discussion=${first}`);
  await expect(saying(lea.page, "Let us keep to the subject.")).toBeVisible();
  await expect(saying(lea.page, "Come and see me."), "it is for one person alone").toHaveCount(0);
  await max.page.goto(`${forum}?discussion=${first}`);
  await expect(saying(max.page, "Come and see me.").getByText(t("activity_forum.private"), { exact: true })).toBeVisible();

  await choose(page, tAccount("activity_forum.discussion.actions"), tAccount("activity_forum.pin"));
  await choose(page, tAccount("activity_forum.discussion.actions"), tAccount("activity_forum.close"));
  await expect(page.getByText(tAccount("activity_forum.closed.told"))).toBeVisible();
  await lea.page.goto(forum);
  const rows = lea.page.getByRole("list", { name: t("activity_forum.list.discussions") }).getByRole("listitem");
  await expect(rows.first().getByRole("link", { name: "The first" }), "it goes before the others").toBeVisible();
  await rows.first().getByRole("link").click();
  await expect(lea.page.getByText(t("activity_forum.closed.told"))).toBeVisible();
  await expect(lea.page.getByRole("button", { name: t("activity_forum.answer.own"), exact: true })).toHaveCount(0);

  await choose(page, tAccount("activity_forum.message.actions", { name: lea.name }), tAccount("activity_forum.delete"));
  await page.getByRole("dialog", { name: tAccount("activity_forum.delete.title.whole") }).getByRole("button", { name: tAccount("activity_forum.delete") }).click();
  await expect(page.getByRole("link", { name: "The second" })).toBeVisible();
  await expect(page.getByRole("link", { name: "The first" })).toHaveCount(0);
});

test("somebody chooses what they are told of", async ({ page, browser, undo }) => {
  const { lea, max, course, module, forum } = await talking(page, browser, undo, {});
  await toldAtOnce(page, undo, course);
  const learner = max.page;
  await learner.goto(forum);
  await learner.getByRole("button", { name: t("activity_forum.notices") }).click();
  const asked = learner.getByRole("dialog", { name: t("activity_forum.notices.title") });
  await expect(asked.getByRole("radio", { name: t("activity_forum.notices.mine") })).toBeChecked();
  await asked.getByRole("radio", { name: t("activity_forum.notices.started.discussions") }).check();
  await expectAccessible(learner);
  await asked.getByRole("button", { name: t("activity_forum.save") }).click();
  await expect(learner.getByText(t("activity_forum.notices.saved"))).toBeVisible();

  const discussion = await started(lea.page, module.id, "The library");
  await expect
    .poll(async () => (await learner.goto("/notifications"), learner.getByText(t("activity_forum.discussion.notification")).count()), { timeout: 60_000 })
    .toBe(1);
  await learner.getByText(t("activity_forum.discussion.notification")).click();
  await expect(learner.getByRole("heading", { name: "The library" })).toBeVisible();
  await learner.getByRole("button", { name: t("activity_forum.follow"), exact: true }).click();
  await expect(learner.getByText(t("activity_forum.follow.on"))).toBeVisible();
  await learner.reload();
  await expect(learner.getByRole("button", { name: t("activity_forum.following"), exact: true })).toBeVisible();

  const answer = await answered(lea.page, discussion, "It opens at nine.");
  await expect
    .poll(async () => (await learner.goto("/notifications"), learner.getByText(t("activity_forum.answer.notification")).count()), { timeout: 60_000 })
    .toBe(1);
  await learner.getByText(t("activity_forum.answer.notification")).click();
  await expect(learner).toHaveURL(new RegExp(`message=${answer}`));
  await expect(saying(learner, "It opens at nine.")).toBeInViewport();
});
