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

/** The reports of a course, each with what it tells. */

import Card from "@mui/material/Card";
import CardContent from "@mui/material/CardContent";
import MuiLink from "@mui/material/Link";
import Stack from "@mui/material/Stack";
import Link from "next/link";

import { Row, RowList } from "@kampus/ui";

import { useI18n } from "../../i18n/I18nProvider";
import { PageHeader } from "../shell/PageHeader";
import type { Report } from "./types";

/** `<ReportList course={id} reports={reports} />` */
export function ReportList({ course, reports }: { readonly course: string; readonly reports: readonly Report[] }) {
  const { t } = useI18n();
  return (
    <Stack spacing={2.5}>
      <PageHeader title={t("course.page.reports")} lead={t("reports.course.lead")} />
      <Card>
        <CardContent>
          <RowList label={t("course.page.reports")}>
            {reports.map(({ code, text, icon }) => (
              <Row
                key={code}
                icon={icon}
                title={
                  <MuiLink component={Link} href={`/courses/${course}/reports/${code}`} color="inherit" underline="hover">
                    {t(text)}
                  </MuiLink>
                }
                meta={t(`${text}.about`)}
              />
            ))}
          </RowList>
        </CardContent>
      </Card>
    </Stack>
  );
}
