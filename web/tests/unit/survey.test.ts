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

import { describe, expect, it } from "vitest";

import { before, beginning, fileOf, newQuestion, questionsOf, renewed, settled, wrongOf } from "../../../crates/activity/plugins/survey/web/src/exchange";
import { answersOf, numberOf, problemOf, type Question, stepsOf, type Writing } from "../../../crates/activity/plugins/survey/web/src/survey";

const option = (id: string, value: string | null = null) => ({ id, text: id, value });
const came: Question = { ...newQuestion("choice"), id: "came", text: "Did you come?", required: true, options: [option("yes"), option("no")] };
const visit: Question = { ...newQuestion("section"), id: "visit", text: "The visit", depends: { question: "came", option: "yes" } };
const hours: Question = { ...newQuestion("number"), id: "hours", text: "How many hours?", min: "0.5", max: "8" };
const other: Question = { ...newQuestion("text"), id: "other", text: "Anything else?" };
const survey = [came, visit, hours, other];
const chose = (id: string): Writing => ({ came: { options: [id], number: "", text: "" } });

describe("what somebody is asked", () => {
  const shown = (writing: Writing) => stepsOf(survey, writing).map(({ section, questions }) => [section?.id ?? null, questions.map(({ id }) => id)]);

  it("leaves out a section that depends on an option until it is chosen, with all it has", () => {
    expect(shown({})).toEqual([[null, ["came"]]]);
    expect(shown(chose("no"))).toEqual([[null, ["came"]]]);
    expect(shown(chose("yes"))).toEqual([[null, ["came"]], ["visit", ["hours", "other"]]]);
  });

  it("does not follow what was answered to a question that is not asked", () => {
    const follows = { ...other, id: "follows", depends: { question: "liked", option: "garden" } };
    const liked = { ...newQuestion("choice"), id: "liked", depends: { question: "came", option: "yes" }, options: [option("garden"), option("library")] };
    const writing = { ...chose("no"), liked: { options: ["garden"], number: "", text: "" } };
    expect(stepsOf([came, liked, follows], writing).flatMap((one) => one.questions.map(({ id }) => id))).toEqual(["came"]);
  });
});

describe("a text between questions", () => {
  it("is called by its first words, without its format", () => {
    expect(beginning("<p>Before&nbsp;you <strong>go</strong> &amp; rest</p>\n<p>Thank you</p>")).toBe("Before you go & rest Thank you");
    expect(beginning(`<p>${"word ".repeat(40)}</p>`)).toMatch(/^word .{70,76}…$/);
    expect([beginning(null), beginning("<p></p>")]).toEqual(["", ""]);
  });
});

describe("an answer", () => {
  it("takes a number however its decimals are separated, and nothing else", () => {
    expect(["2,5", " 3 ", "-1.25", "1.2.3", "2h", ""].map(numberOf)).toEqual(["2.5", "3", "-1.25", null, null, null]);
  });

  it("is told what is wrong with it before it is sent", () => {
    const number = (text: string) => problemOf(hours, { options: [], number: text, text: "" });
    expect([problemOf(came, undefined), problemOf(other, undefined), number("two"), number("9"), number("0,25"), number("2,5")]).toEqual(["required", null, "number", "range", "range", null]);
  });

  it("is sent only when it says something", () => {
    expect(answersOf(survey, { ...chose("yes"), other: { options: [], number: "", text: "  " } })).toEqual([{ question: "came", options: ["yes"], number: null, text: null }]);
  });
});

describe("the questions that are prepared", () => {
  it("are asked always once what they depended on is not before them", () => {
    expect(before(survey, 1).map(({ id }) => id)).toEqual(["came"]);
    expect(settled(survey)[1]?.depends).toEqual({ question: "came", option: "yes" });
    expect(settled([visit, came])[0]?.depends).toBeNull();
    expect(settled([{ ...came, options: [option("no")] }, visit])[1]?.depends).toBeNull();
  });

  it("have in a copy identifiers of their own, and depend on each other as before", () => {
    const [first, second] = renewed(survey);
    expect(first?.id).not.toBe("came");
    expect(second?.depends).toEqual({ question: first?.id, option: first?.options?.[0]?.id });
    expect(second?.text).toBe("The visit");
  });

  it("go to a file and come back, and another file is not taken for one", () => {
    const back = questionsOf(fileOf(survey));
    expect(back?.map(({ kind, text }) => [kind, text])).toEqual(survey.map(({ kind, text }) => [kind, text]));
    expect([questionsOf("no"), questionsOf("{}"), questionsOf(JSON.stringify({ format: "kampus-survey-questions", questions: [{ id: "1", kind: "drawing" }] }))]).toEqual([null, null, null]);
  });

  it("are told what they lack", () => {
    const rating = { ...newQuestion("rating"), text: "How was it?" };
    const wrong = [newQuestion("section"), newQuestion("text"), { ...newQuestion("choice"), text: "Which?" }, rating, { ...rating, options: [option("a", "1"), option("b")] }, { ...hours, min: "9" }].map(wrongOf);
    expect(wrong).toEqual([null, "text", "options", null, "values", "range"]);
  });
});
