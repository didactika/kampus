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
// @package   web/src
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

"use client";

/** The editor of the content of a course, asked for only when the edit mode shows it, so whoever reads the course never loads it. */

import dynamic from "next/dynamic";

import { Loading } from "@kampus/ui";

import { useI18n } from "../../../i18n/I18nProvider";
import type { CourseBuilderProps } from "./CourseBuilder";

/** What shows while the editor arrives. */
function Arriving() {
  const { t } = useI18n();
  return <Loading label={t("loading")} />;
}

const CourseBuilder = dynamic(() => import("./CourseBuilder").then((module) => module.CourseBuilder), { ssr: false, loading: Arriving });

/** `<ContentEditor course={id} sections={sections} … />`, with the props of `CourseBuilder`. */
export function ContentEditor(props: CourseBuilderProps) {
  return <CourseBuilder {...props} />;
}
