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
// @package   kampus-activity-survey
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

/**
 * What the pages of a survey share: what they read, which questions somebody is asked by what they have answered, and
 * where its lists are read.
 */

import type { Schema } from "@kampus/sdk";
import { listAddress, type PageAddress } from "@kampus/web/host/lists";

/** A survey as the person finds it. */
export type Survey = Schema<"ActivitySurveySurvey">;

/** A question, or what stands between questions. */
export type Question = Schema<"ActivitySurveyQuestion">;

/** What a question asks for. */
export type Kind = Question["kind"];

/** What was answered to a question. */
export type Answer = Schema<"ActivitySurveyAnswer">;

/** What a survey adds up to. */
export type Results = Schema<"ActivitySurveyResults">;

/** What a question adds up to. */
export type QuestionResults = Schema<"ActivitySurveyQuestionResults">;

/** How many people take part. */
export type Participation = Schema<"ActivitySurveyParticipation">;

/** A page of the people of a survey with names. */
export type Respondents = Schema<"ActivitySurveyRespondents">;

/** What was answered at once, and a page of it. */
export type Response = Schema<"ActivitySurveyResponse">;
export type Responses = Schema<"ActivitySurveyResponses">;

/** A page of what was written to a question. */
export type Writings = Schema<"ActivitySurveyWritings">;

/** A group of the course. */
export interface Group {
  readonly id: string;
  readonly name: string;
}

/** What somebody has written to a question, as its field holds it. */
export interface Written {
  readonly options: readonly string[];
  readonly number: string;
  readonly text: string;
}

/** What they have written so far, by question. */
export type Writing = Readonly<Record<string, Written>>;

/** Nothing written yet. */
export const BLANK: Written = { options: [], number: "", text: "" };

/** Whether somebody answers it. */
export const asks = (question: Question): boolean => question.kind !== "section" && question.kind !== "note";

/** `writingOf(survey.mine)`: answers as their fields hold them. */
export function writingOf(answers: readonly Answer[]): Writing {
  return Object.fromEntries(
    answers.map((answer) => [answer.question, { options: answer.options ?? [], number: answer.number == null ? "" : String(answer.number), text: answer.text ?? "" }]),
  );
}

/** `numberOf("2,5")`: a number as it is sent, whatever separates its decimals; nothing for what is none. */
export function numberOf(text: string): string | null {
  const plain = text.trim().replace(",", ".");
  return /^-?\d+(\.\d+)?$/.test(plain) ? plain : null;
}

/** Whether a question has no answer. */
export function unanswered(written: Written | undefined): boolean {
  return !written || (written.options.length === 0 && written.number.trim() === "" && written.text.trim() === "");
}

/** What is sent of some questions: the answers that have something. A number that is none goes as it was written. */
export function answersOf(questions: readonly Question[], writing: Writing): Answer[] {
  return questions.flatMap((question): Answer[] => {
    const written = writing[question.id];
    if (!asks(question) || !written || unanswered(written)) return [];
    const base = { question: question.id, options: [], number: null, text: null };
    if (question.kind === "number") return [{ ...base, number: numberOf(written.number) }];
    if (question.kind === "text") return [{ ...base, text: written.text }];
    return [{ ...base, options: [...written.options] }];
  });
}

/** What is shown together: what follows a section up to the next, or what comes before the first. */
export interface Step {
  /** The section, or none before the first. */
  readonly section: Question | null;
  readonly questions: readonly Question[];
}

/**
 * What somebody is asked by what they have written: a question that depends on an option, once it is chosen in a question
 * they are asked, and what is in a section, when the section is. A step without anything is left out.
 */
export function stepsOf(questions: readonly Question[], writing: Writing): Step[] {
  const chosen = new Set<string>();
  const steps: { section: Question | null; questions: Question[] }[] = [{ section: null, questions: [] }];
  let within = true;
  for (const question of questions) {
    const own = !question.depends || chosen.has(`${question.depends.question} ${question.depends.option}`);
    if (question.kind === "section") {
      within = own;
      if (own) steps.push({ section: question, questions: [] });
      continue;
    }
    if (!own || !within) continue;
    steps.at(-1)?.questions.push(question);
    for (const option of writing[question.id]?.options ?? []) chosen.add(`${question.id} ${option}`);
  }
  return steps.filter((step) => step.questions.length > 0);
}

/** What is wrong with an answer before it is sent, by the rule it breaks; nothing for one that is right. */
export function problemOf(question: Question, written: Written | undefined): "required" | "number" | "range" | null {
  if (!asks(question)) return null;
  if (!written || unanswered(written)) return question.required ? "required" : null;
  if (question.kind !== "number") return null;
  const number = numberOf(written.number);
  if (number === null) return "number";
  const under = question.min != null && Number(number) < Number(question.min);
  const over = question.max != null && Number(number) > Number(question.max);
  return under || over ? "range" : null;
}

/** What the list of people shows when nobody asks anything: everybody. */
export const EVERYBODY = { q: "", show: "all", group: "" } as const;

/** Where the pages of the people of a survey are read: `all`, those who `answered` or those `missing`. */
export function peopleAddress(module: string, { q, show, group }: Readonly<Record<keyof typeof EVERYBODY, string>>): PageAddress {
  const answered = show === "answered" ? "true" : show === "missing" ? "false" : undefined;
  return listAddress(`/activity_survey/surveys/${module}/people`, { search: q, group, answered });
}

/** Where the pages of the responses are read, all of them or those of a person. */
export function responsesAddress(module: string, account?: string): PageAddress {
  return listAddress(`/activity_survey/surveys/${module}/responses`, { account });
}
