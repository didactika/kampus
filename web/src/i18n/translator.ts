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
 * The messages and the formats of a language, from the texts it is given: nothing here holds the texts of a language, so
 * the browser loads only those of the page (see `generated`).
 */

/** The texts of a language, by key. */
export type Texts = Readonly<Record<string, string>>;

/** The texts of a language, and the keys of those it takes from English. */
export interface Bundle {
  readonly texts: Texts;
  readonly missing: readonly string[];
}

/** The languages written right to left. */
const RIGHT_TO_LEFT = new Set(["ar", "fa", "he", "ur"]);

/** The direction of a language. */
export function directionOf(language: string): "ltr" | "rtl" {
  return RIGHT_TO_LEFT.has(language) ? "rtl" : "ltr";
}

/** What a campus calls something of its own, such as a course: the word for one, for several and its gender. */
export interface Word {
  readonly singular: string;
  readonly plural: string;
  /** Its gender, in a language where the words around it agree with it. */
  readonly gender?: string | null;
}

/** The words a campus uses in place of those of the texts, by the code of the term, such as `courses.course`. */
export type Words = Readonly<Record<string, Word>>;

/** A word a message names: `{courses.course}`, `{Courses.course}` with a capital, `{courses.course:a}` in a form, `{courses.course:many}` for several. */
const NAMED = /\{(\w+(?:\.\w+)+)((?::\w+)*)\}/g;

/**
 * Puts in a text the words it names, each as the campus calls it or else as the texts of the module do
 * (`<code>.term.one`, `.many` and `.gender`). A form is a text of the language with what goes around the word or agrees
 * with it (`grammar.el`: "el {word}"), of its own for several, for a gender and for the words `grammar.sound` matches, in
 * that order: `grammar.el.many.feminine`, `grammar.a.sound`.
 */
function named(text: string, texts: Texts, words: Words): string {
  return text.replace(NAMED, (whole, asked: string, forms: string) => {
    const code = asked.charAt(0).toLowerCase() + asked.slice(1);
    const own = words[code];
    const wanted = forms.split(":").filter(Boolean);
    const many = wanted.includes("many");
    const word = many ? (own?.plural ?? texts[`${code}.term.many`]) : (own?.singular ?? texts[`${code}.term.one`]);
    if (word === undefined) return whole;
    const form = wanted.find((one) => one !== "many");
    const told = form ? inForm(form, word, many, own?.gender ?? texts[`${code}.term.gender`], texts) : word;
    return asked.charAt(0) === code.charAt(0) ? told : told.charAt(0).toUpperCase() + told.slice(1);
  });
}

/** A word in a form of the language: the text of the form that says the most about it. */
function inForm(form: string, word: string, many: boolean, gender: string | undefined, texts: Texts): string {
  const sound = texts["grammar.sound"];
  const sounds = sound !== undefined && new RegExp(sound, "iu").test(word);
  let key = `grammar.${form}`;
  let text = texts[key] ?? "{word}";
  for (const [part, holds] of [["many", many], [gender ?? "", Boolean(gender)], ["sound", sounds]] as const) {
    if (!holds) continue;
    const more = texts[`${key}.${part}`];
    if (more === undefined) continue;
    key = `${key}.${part}`;
    text = more;
  }
  return text.replace("{word}", word);
}

/** What fills the `{name}` placeholders of a message. */
export type Values = Readonly<Record<string, string | number>>;

/** Gives a message of a language with `{name}` placeholders filled in. */
export interface Translate {
  (key: string, values?: Values): string;
}

/**
 * The messages of a language: a key with no text shows as itself. When the values carry a count `n` and the key has
 * plural forms (`<key>.one`, `<key>.other`…, as `Intl.PluralRules` names them), the form of that count is used. A number is
 * told as the language writes it ("20,000"); what is not an amount, such as a year, is given as a text. What it
 * names of the campus, such as its courses, is told with the words given (see `named`). `more` are the texts of what is
 * not part of this client, such as the plugins the campus installed: they never take the place of those of the client.
 */
export function translatorOf(language: string, texts: Texts, words: Words = {}, more: Texts = {}): Translate {
  const rules = new Intl.PluralRules(language);
  const amounts = new Intl.NumberFormat(language, { maximumFractionDigits: 5 });
  const told = new Map<string, string>();
  /** The text of a key with the words it names, put in it once. */
  const worded = (key: string): string | undefined => {
    const text = texts[key] ?? (Object.hasOwn(more, key) ? more[key] : undefined);
    if (text === undefined || !text.includes(".")) return text;
    const known = told.get(key) ?? named(text, texts, words);
    told.set(key, known);
    return known;
  };
  return (key, values = {}) => {
    const count = values["n"];
    const plural = typeof count === "number" ? (worded(`${key}.${rules.select(count)}`) ?? worded(`${key}.other`)) : undefined;
    const text = plural ?? worded(key) ?? key;
    return text.replace(/\{(\w+)\}/g, (_, name: string) => {
      const value = values[name] ?? "";
      return typeof value === "number" ? amounts.format(value) : value;
    });
  };
}

/**
 * `textOr(t, "widget_text.name", "Text")`: the message of a key that may have none, such as the name of something a
 * plugin or a campus declares, or a fallback.
 */
export function textOr(t: Translate, key: string, fallback: string): string {
  const text = t(key);
  return text === key ? fallback : text;
}

/** The formats of a language in a time zone. */
export interface Formats {
  /** A date and time. */
  readonly date: (iso: string) => string;
  /** The time of a moment, for one of today. */
  readonly time: (iso: string) => string;
  /** A day. */
  readonly day: (iso: string) => string;
  /** A day of the calendar chosen as such and kept as its midnight in UTC, the same day wherever it is read. */
  readonly calendarDay: (iso: string) => string;
  /** How long ago a moment was ("2 hours ago"), or its date and time after a week. */
  readonly relative: (iso: string, now?: number) => string;
  /** A number. */
  readonly number: (value: string | number) => string;
  /** A number as somebody types it in a field: with the decimal mark of the language and all its decimals. */
  readonly typed: (value: string | number) => string;
  /** The name of a language, with a capital, or its code. */
  readonly languageName: (code: string) => string;
}

/** The units a moment is told in, with how many of each make the next. */
const STEPS: readonly (readonly [Intl.RelativeTimeFormatUnit, number])[] = [["second", 60], ["minute", 60], ["hour", 24], ["day", 7]];

/** The name of a language in another, or in itself, with its first letter in capitals; its code when it has no name. */
export function languageNameOf(code: string, language = code): string {
  try {
    const name = new Intl.DisplayNames([language], { type: "language" }).of(code) ?? code;
    return name.charAt(0).toLocaleUpperCase(language) + name.slice(1);
  } catch {
    return code;
  }
}

/** The formats of a language, telling moments in a time zone; each is made once and used for every value. */
export function formatsOf(language: string, timeZone: string): Formats {
  const dates = new Intl.DateTimeFormat(language, { dateStyle: "medium", timeStyle: "short", timeZone });
  const times = new Intl.DateTimeFormat(language, { timeStyle: "short", timeZone });
  const days = new Intl.DateTimeFormat(language, { dateStyle: "medium", timeZone });
  const calendar = new Intl.DateTimeFormat(language, { dateStyle: "medium", timeZone: "UTC" });
  const relatives = new Intl.RelativeTimeFormat(language, { numeric: "auto" });
  const numbers = new Intl.NumberFormat(language, { maximumFractionDigits: 5 });
  const mark = numbers.formatToParts(0.5).find((part) => part.type === "decimal")?.value ?? ".";
  const names = new Map<string, string>();
  const date = (iso: string) => dates.format(new Date(iso));
  return {
    date,
    time: (iso) => times.format(new Date(iso)),
    day: (iso) => days.format(new Date(iso)),
    calendarDay: (iso) => calendar.format(new Date(iso)),
    relative: (iso, now = Date.now()) => {
      let value = Math.round((new Date(iso).getTime() - now) / 1000);
      for (const [unit, size] of STEPS) {
        if (Math.abs(value) < size) return relatives.format(value, unit);
        value = Math.round(value / size);
      }
      return date(iso);
    },
    number: (value) => numbers.format(Number(value)),
    typed: (value) => String(value).replace(".", mark),
    languageName: (code) => {
      const known = names.get(code) ?? languageNameOf(code, language);
      names.set(code, known);
      return known;
    },
  };
}
