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
 * Questions as they are written and as they go from one survey to another: new ones of each kind, a set with identifiers
 * of its own, and the file they are taken in.
 */

import { identifier } from "@kampus/web/host/client";

import type { Kind, Question } from "./survey";

/** The kinds of question, in the order they are offered, with the icon of each. */
export const KINDS: readonly { readonly kind: Kind; readonly icon: string }[] = [
  { kind: "choice", icon: "checklist" },
  { kind: "rating", icon: "star" },
  { kind: "number", icon: "pin" },
  { kind: "text", icon: "notes" },
  { kind: "section", icon: "view_agenda" },
  { kind: "note", icon: "article" },
];

/** What the file of questions says it is. */
const FORMAT = "kampus-survey-questions";

/** How many steps a new rating has. */
const STEPS = 5;

/** `newQuestion("choice")`: a question nobody has written yet. */
export function newQuestion(kind: Kind): Question {
  const option = (text: string, value: string | null) => ({ id: identifier(), text, value });
  const options = kind === "choice" ? [option("", null), option("", null)] : kind === "rating" ? Array.from({ length: STEPS }, (_, at) => option(String(at + 1), String(at + 1))) : [];
  return { id: identifier(), kind, text: "", content: "", required: false, several: false, options, min: null, max: null, long: false, depends: null };
}

/** `renewed(questions)`: the same questions with new identifiers, so they are nobody else's. */
export function renewed(questions: readonly Question[]): Question[] {
  const names = new Map<string, string>();
  const other = (id: string) => {
    const name = names.get(id) ?? identifier();
    names.set(id, name);
    return name;
  };
  return questions.map((question) => ({
    ...question,
    id: other(question.id),
    options: (question.options ?? []).map((option) => ({ ...option, id: other(option.id) })),
    depends: question.depends ? { question: other(question.depends.question), option: other(question.depends.option) } : null,
  }));
}

/** The questions a set of them may depend on: those before a place that have options. */
export function before(questions: readonly Question[], index: number): Question[] {
  return questions.slice(0, index).filter((question) => question.options?.length);
}

/** `settled(questions)`: the same questions, each asked always when what it depended on is not before it any more. */
export function settled(questions: readonly Question[]): Question[] {
  return questions.map((question, index) => {
    const { depends } = question;
    if (!depends) return question;
    const there = before(questions, index).some((one) => one.id === depends.question && one.options?.some((option) => option.id === depends.option));
    return there ? question : { ...question, depends: null };
  });
}

/** The first thing wrong with a question as it is written, by the name of its text; nothing for one that is right. */
export function wrongOf(question: Question): "text" | "options" | "values" | "range" | null {
  if (question.kind !== "section" && question.kind !== "note" && !question.text?.trim()) return "text";
  const options = question.options ?? [];
  if (question.kind === "choice" || question.kind === "rating") {
    if (options.length < 2 || options.some((option) => !option.text.trim())) return "options";
    if (question.kind === "rating" && options.some((option) => option.value == null || !Number.isFinite(Number(option.value)) || String(option.value).trim() === "")) return "values";
  }
  if (question.min != null && question.max != null && Number(question.min) > Number(question.max)) return "range";
  return null;
}

/** The first words of a formatted text, without its format; nothing for one that has none. */
export function beginning(content: string | null | undefined): string {
  const words = (content ?? "")
    .replace(/<[^>]*>/g, " ")
    .replace(/&(amp|lt|gt|quot|nbsp|#39);/g, (_, name: string) => ({ amp: "&", lt: "<", gt: ">", quot: '"', nbsp: " " })[name] ?? "'")
    .replace(/\s+/g, " ")
    .trim();
  return words.length > 80 ? `${words.slice(0, 80).trimEnd()}…` : words;
}

/** `fileOf(questions)`: the file they are taken in. */
export function fileOf(questions: readonly Question[]): string {
  return JSON.stringify({ format: FORMAT, version: 1, questions }, null, 2);
}

/** `questionsOf(text)`: the questions of a file, with identifiers of their own, or nothing when it is another file. */
export function questionsOf(text: string): Question[] | null {
  try {
    const file: unknown = JSON.parse(text);
    if (typeof file !== "object" || file === null || !("format" in file) || file.format !== FORMAT || !("questions" in file) || !Array.isArray(file.questions)) return null;
    const known = file.questions.every((one: unknown) => typeof one === "object" && one !== null && "id" in one && "kind" in one && KINDS.some(({ kind }) => kind === one.kind));
    return known ? renewed((file.questions as Question[]).map((one) => ({ ...newQuestion(one.kind), ...one }))) : null;
  } catch {
    return null;
  }
}
