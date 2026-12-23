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

"use client";

/**
 * The courses a list offers to choose from, found by the server as the person types: a campus may hold thousands, so
 * they are never all read to choose one. Those already chosen are always offered, by the names the page knows.
 */

import { useMemo, useState } from "react";

import type { SelectOption } from "@kampus/ui";

import { useI18n } from "../../i18n/I18nProvider";
import { useRead, useSettled } from "../shell/useRead";
import type { CatalogueAnswer, CatalogueItem } from "./catalogue";

/** What `useCourseSearch` gives a list. */
export interface CourseSearch {
  readonly options: readonly SelectOption[];
  /** Told what is typed in the list. */
  readonly onSearch: (words: string) => void;
}

/** The props of `useCourseSearch`. */
export interface CourseSearchOptions {
  readonly campus: string;
  /** What is chosen now, which stays among the options whatever is searched. */
  readonly chosen: readonly string[];
  /** The options the page knows by name: those chosen, and anything else the list offers beside the courses. */
  readonly known: readonly SelectOption[];
  /** What stands for a course: its id unless said otherwise, such as its scope. */
  readonly valueFor?: (course: CatalogueItem) => string;
  /** A course not offered, such as the one the page is about. */
  readonly except?: string;
}

/** What stands for a course by default. */
const byId = (course: CatalogueItem) => course.id;

/** `const { options, onSearch } = useCourseSearch({ campus, chosen, known })`, both given to a `SelectField` or a `MultiSelectField`. */
export function useCourseSearch({ campus, chosen, known, valueFor = byId, except }: CourseSearchOptions): CourseSearch {
  const { language } = useI18n();
  const [words, setWords] = useState("");
  const asked = useSettled(words.trim());
  const { data } = useRead<CatalogueAnswer>(`/courses/campuses/${campus}/catalogue?locale=${encodeURIComponent(language)}${asked ? `&q=${encodeURIComponent(asked)}` : ""}`);
  const options = useMemo(() => {
    const typed = asked.toLowerCase();
    const own = new Set(known.map((option) => option.value));
    const found = (data?.items ?? []).filter((course) => course.id !== except && !own.has(valueFor(course))).map((course) => ({ value: valueFor(course), label: course.full_name, group: course.category.path.join(" / ") }));
    // The courses of a category follow one another, as a list tells them.
    return [...known.filter((option) => chosen.includes(option.value) || option.label.toLowerCase().includes(typed)), ...found].sort((a, b) => (a.group ?? "").localeCompare(b.group ?? "") || a.label.localeCompare(b.label));
  }, [known, chosen, data, asked, valueFor, except]);
  return { options, onSearch: setWords };
}
