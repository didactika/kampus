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

/** What fills the `{name}` placeholders of a message. */
export type Values = Readonly<Record<string, string | number>>;

/** Gives a message of a language with `{name}` placeholders filled in. */
export interface Translate {
  (key: string, values?: Values): string;
}

/**
 * The messages of a language: a key with no text shows as itself. When the values carry a count `n` and the key has
 * plural forms (`<key>.one`, `<key>.other`…, as `Intl.PluralRules` names them), the form of that count is used.
 */
export function translatorOf(language: string, texts: Texts): Translate {
  const rules = new Intl.PluralRules(language);
  return (key, values = {}) => {
    const count = values["n"];
    const plural = typeof count === "number" ? (texts[`${key}.${rules.select(count)}`] ?? texts[`${key}.other`]) : undefined;
    const text = plural ?? texts[key] ?? key;
    return text.replace(/\{(\w+)\}/g, (_, name: string) => String(values[name] ?? ""));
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
    languageName: (code) => {
      const known = names.get(code) ?? languageNameOf(code, language);
      names.set(code, known);
      return known;
    },
  };
}
