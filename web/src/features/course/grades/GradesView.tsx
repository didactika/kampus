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

/** The grades of a course in tabs: the grader report, how the course grades, and its exports. */

import Stack from "@mui/material/Stack";
import Tab from "@mui/material/Tab";
import Tabs from "@mui/material/Tabs";
import Link from "next/link";

import { Icon } from "@kampus/ui";

import { useI18n } from "../../../i18n/I18nProvider";
import { PageHeader } from "../../shell/PageHeader";
import { ExportsPanel } from "./ExportsPanel";
import { GradebookSetup } from "./GradebookSetup";
import { GraderReport } from "./GraderReport";
import { GradingPanel, type GradingPanelProps } from "./GradingPanel";
import type { Showing } from "./show";
import { type CategoryView, type ExportView, GRADE_TABS, type GradeTab, type RecordView, type ReportRow } from "./types";

/** The icon of each tab. */
const ICONS: Readonly<Record<GradeTab, string>> = { report: "grading", setup: "account_tree", scales: "text_fields", exports: "download" };

/** The props of `GradesView`. */
export interface GradesViewProps {
  readonly course: { readonly id: string; readonly full_name: string; readonly scope: string };
  readonly tab: GradeTab;
  readonly records: readonly RecordView[];
  readonly categories: readonly CategoryView[];
  /** A row per participant with their grades, then those who no longer take part. */
  readonly rows: readonly ReportRow[];
  readonly names: Readonly<Record<string, string>>;
  readonly exports: readonly ExportView[];
  /** How the course shows its grades, with every version of a scale they were given with. */
  readonly showing: Showing;
  /** The scales offered to its records, for the tabs that need them, and the settings of how grades are shown. */
  readonly grading: Pick<GradingPanelProps, "scales" | "settings" | "installed">;
}

/** `<GradesView course={course} tab="report" … />` */
export function GradesView({ course, tab, records, categories, rows, names, exports, showing, grading }: GradesViewProps) {
  const { t } = useI18n();
  const base = `/courses/${course.id}/grades`;
  return (
    <Stack spacing={2.5}>
      <PageHeader title={t("grades.title")} lead={course.full_name} back={{ href: `/courses/${course.id}`, label: t("builder.back") }} />
      <Tabs value={tab} variant="scrollable" allowScrollButtonsMobile aria-label={t("grades.title")}>
        {GRADE_TABS.map((value) => (
          <Tab key={value} value={value} component={Link} href={value === "report" ? base : `${base}?tab=${value}`} label={t(`grades.tab.${value}`)} icon={<Icon name={ICONS[value]} size="small" />} iconPosition="start" />
        ))}
      </Tabs>
      {tab === "report" ? <GraderReport records={records} rows={rows} names={names} showing={showing} /> : null}
      {tab === "setup" ? <GradebookSetup course={course.id} records={records} categories={categories} scales={grading.scales} used={showing.scales} /> : null}
      {tab === "scales" ? <GradingPanel scope={course.scope} name={course.full_name} letters={showing.letters ?? null} {...grading} /> : null}
      {tab === "exports" ? <ExportsPanel course={course.id} exports={exports} /> : null}
    </Stack>
  );
}
