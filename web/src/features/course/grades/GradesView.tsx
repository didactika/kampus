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

/** The grades of a course in tabs: the grader report, how the course grades, and its exports; each tab loads what it shows. */

import Stack from "@mui/material/Stack";
import dynamic from "next/dynamic";

import { useI18n } from "../../../i18n/I18nProvider";
import type { Served } from "../../lists/usePagedRead";
import { PageHeader } from "../../shell/PageHeader";
import { PageTabs } from "../../shell/PageTabs";
import { courseHref } from "../frame/tabs";
import { GraderReport } from "./GraderReport";
import type { GradingPanelProps } from "./GradingPanel";
import type { Showing } from "./show";
import { type CategoryView, type ExportView, GRADE_TABS, type GradeTab, type RecordView, type ReportPage } from "./types";

const GradebookSetup = dynamic(() => import("./GradebookSetup").then((module) => module.GradebookSetup));
const GradingPanel = dynamic(() => import("./GradingPanel").then((module) => module.GradingPanel));
const ExportsPanel = dynamic(() => import("./ExportsPanel").then((module) => module.ExportsPanel));

/** The icon of each tab. */
const ICONS: Readonly<Record<GradeTab, string>> = { report: "grading", setup: "account_tree", scales: "text_fields", exports: "download" };

/** The props of `GradesView`. */
export interface GradesViewProps {
  readonly course: { readonly id: string; readonly full_name: string; readonly scope: string };
  readonly tab: GradeTab;
  readonly records: readonly RecordView[];
  readonly categories: readonly CategoryView[];
  /** The first page of the people of the report with their grades. */
  readonly people: Served<ReportPage>;
  readonly exports: readonly ExportView[];
  /** How the course shows its grades, with every version of a scale they were given with. */
  readonly showing: Showing;
  /** The scales offered to its records, for the tabs that need them, and the settings of how grades are shown. */
  readonly grading: Pick<GradingPanelProps, "scales" | "settings" | "installed">;
}

/** `<GradesView course={course} tab="report" … />` */
export function GradesView({ course, tab, records, categories, people, exports, showing, grading }: GradesViewProps) {
  const { t } = useI18n();
  return (
    <Stack spacing={2.5}>
      <PageHeader
        title={t("grades.title")}
        tabs={<PageTabs base={courseHref(course.id, "grades")} tab={tab} label={t("grades.title")} tabs={GRADE_TABS.map((id) => ({ id, label: t(`grades.tab.${id}`), icon: ICONS[id] }))} />}
      />
      {tab === "report" ? <GraderReport course={course.id} records={records} people={people} showing={showing} /> : null}
      {tab === "setup" ? <GradebookSetup course={course.id} records={records} categories={categories} scales={grading.scales} used={showing.scales} /> : null}
      {tab === "scales" ? <GradingPanel scope={course.scope} name={course.full_name} letters={showing.letters ?? null} {...grading} /> : null}
      {tab === "exports" ? <ExportsPanel course={course.id} exports={exports} /> : null}
    </Stack>
  );
}
