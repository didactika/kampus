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


/** The language of a request, its direction, its messages and its formats. */

import { describe, expect, it } from "vitest";

import { completenessOf, gendersOf, languageOf, matching, spokenOf, translator } from "../../src/i18n/bundles";
import { BUNDLES } from "../../src/i18n/generated/bundles";
import { directionOf, formatsOf, languageNameOf, translatorOf } from "../../src/i18n/translator";

describe("an amount in a message", () => {
  const texts = { "people.one": "{n} person", "people.other": "{n} people", since: "Since {year}" };

  it("is told as the language writes it, with the form of its count, and a text as it is", () => {
    expect(translatorOf("en", texts)("people", { n: 20000 })).toBe("20,000 people");
    expect(translatorOf("es", texts)("people", { n: 20000 })).toBe("20.000 people");
    expect(translatorOf("en", texts)("people", { n: 1 })).toBe("1 person");
    expect(translatorOf("en", texts)("since", { year: "2026" })).toBe("Since 2026");
  });
});

describe("the language of a request", () => {
  it("is the first the shell speaks, English otherwise", () => {
    expect(languageOf("fr-FR,es;q=0.8,en;q=0.5")).toBe("es");
    expect(languageOf("de-DE")).toBe("en");
    expect(languageOf(null)).toBe("en");
  });

  it("is one the site has installed, the default of the campus when the browser asks for none of them", () => {
    expect(languageOf("es-ES,es;q=0.9", ["en"], "en")).toBe("en");
    expect(languageOf("de-DE", ["en", "es"], "es")).toBe("es");
    expect(languageOf("de-DE", ["es"], "en")).toBe("es");
  });

  it("is matched by its region, by its main language, or by a regional form of it, in that order", () => {
    expect(matching("pt-BR", ["en", "pt", "pt-BR"])).toBe("pt-BR");
    expect(matching("pt-PT", ["en", "pt-BR", "pt"])).toBe("pt");
    expect(matching("pt", ["en", "pt-BR"])).toBe("pt-BR");
    expect(matching("de", ["en", "pt-BR"])).toBeUndefined();
  });

  it("is spoken only when installed and with texts, English when none is", () => {
    expect(spokenOf(["es", "en", "xx"])).toEqual(["en", "es"]);
    expect(spokenOf(["xx"])).toEqual(["en"]);
    expect(completenessOf("en")).toBe(1);
    expect(completenessOf("xx")).toBe(0);
  });

  it("gives the direction of the language", () => {
    expect(directionOf("es")).toBe("ltr");
    expect(directionOf("ar")).toBe("rtl");
  });
});

describe("messages", () => {
  it("fill their placeholders and fall back to English, then to the key", () => {
    const t = translator("es");
    expect(t("messages.unread", { n: 3 })).toBe("3 sin leer");
    expect(t("no.such.key")).toBe("no.such.key");
  });

  it("are complete in English and Spanish, and no language has a key English lacks", () => {
    for (const [language, { missing }] of Object.entries(BUNDLES)) expect(missing, language).toEqual([]);
    // Each language has its own grammar.
    const own = (key: string) => key.startsWith("grammar.") || key.endsWith(".term.gender");
    expect(Object.keys(BUNDLES["es"]!.texts).filter((key) => !own(key))).toEqual(Object.keys(BUNDLES["en"]!.texts).filter((key) => !own(key)));
  });

  it("fill the same values in every language", () => {
    const values = (text: string) => [...text.matchAll(/\{(\w+)\}/g)].map((found) => found[1]).sort();
    for (const [key, text] of Object.entries(BUNDLES["en"]!.texts)) expect(values(BUNDLES["es"]!.texts[key]!), key).toEqual(values(text));
  });

  it("name what a module declares with words and forms the language has", () => {
    for (const [language, { texts }] of Object.entries(BUNDLES)) {
      const broken = Object.entries(texts).filter(([, text]) =>
        [...text.matchAll(/\{(\w+(?:\.\w+)+)((?::\w+)*)\}/g)].some(([, code, forms]) => {
          const word = code!.charAt(0).toLowerCase() + code!.slice(1);
          return texts[`${word}.term.one`] === undefined || texts[`${word}.term.many`] === undefined || forms!.split(":").some((form) => form && form !== "many" && texts[`grammar.${form}`] === undefined);
        }),
      );
      expect(broken, language).toEqual([]);
    }
  });

  it("choose the plural form of a count", () => {
    expect(translator("es")("course.section.count", { n: 1 })).toBe("1 actividad");
    expect(translator("es")("course.section.count", { n: 3 })).toBe("3 actividades");
    expect(translator("en")("catalogue.found", { n: 1 })).toBe("1 course");
  });

  it("format numbers and names of languages in the language", () => {
    expect(formatsOf("es", "UTC").number("1234.5")).toBe("1234,5");
    expect(formatsOf("en", "UTC").languageName("es")).toBe("Spanish");
    expect(languageNameOf("es")).toBe("Español");
    expect(languageNameOf("not a language")).toBe("not a language");
  });

  it("tell a moment in the time zone given, and a day of the calendar the same day everywhere", () => {
    const { day, calendarDay, relative } = formatsOf("en", "America/Santo_Domingo");
    expect(day("2030-01-15T02:00:00Z")).toBe("Jan 14, 2030");
    expect(calendarDay("2030-01-15T00:00:00Z")).toBe("Jan 15, 2030");
    expect(relative("2030-01-15T00:00:00Z", Date.parse("2030-01-15T02:00:00Z"))).toBe("2 hours ago");
  });
});

describe("the words of a campus", () => {
  const subject = { "courses.course": { singular: "asignatura", plural: "asignaturas", gender: "feminine" } };

  it("take the place of those of the texts, and what goes with them agrees", () => {
    const [t, renamed] = [translator("es"), translator("es", subject)];
    expect([t("admin.courses.course.made"), renamed("admin.courses.course.made")]).toEqual(["Curso creado.", "Asignatura creada."]);
    expect([t("catalogue.all"), renamed("catalogue.all")]).toEqual(["Todos los cursos", "Todas las asignaturas"]);
    expect([t("calendar.open.course"), renamed("calendar.open.course")]).toEqual(["Ir al curso", "Ir a la asignatura"]);
    expect(renamed("catalogue.found", { n: 2 })).toBe("2 asignaturas");
    expect(translator("es")("catalogue.all"), "nobody else reads them").toBe("Todos los cursos");
  });

  it("take the article their sound asks for", () => {
    const calls = (singular: string) => translator("en", { "courses.course": { singular, plural: `${singular}s` } })("admin.people.where.course");
    expect(["course", "assignment", "unit"].map(calls)).toEqual(["In a course", "In an assignment", "In a unit"]);
    const room = { "courses.course": { singular: "aula", plural: "aulas", gender: "feminine" } };
    expect(translator("es", room)("calendar.open.course")).toBe("Ir al aula");
    expect(translator("es", room)("catalogue.all")).toBe("Todas las aulas");
  });

  it("have a gender only where others agree with them", () => {
    expect(gendersOf("es")).toEqual(["masculine", "feminine"]);
    expect(gendersOf("en")).toEqual([]);
  });
});
