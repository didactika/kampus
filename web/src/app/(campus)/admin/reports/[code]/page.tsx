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

/** A report about the whole campus, for whoever may read it. */

import type { Metadata } from "next";
import { notFound } from "next/navigation";

import { reportData } from "../../../../../features/reports/report-data";
import { ReportView } from "../../../../../features/reports/ReportView";
import { abilitiesIn } from "../../../../../features/session/abilities";
import { signedInAccount } from "../../../../../features/session/current-account";
import { requestI18n } from "../../../../../i18n/server";
import { textOfReport } from "../../../../../features/reports/asked";

/** The props of the page. */
interface ReportProps {
  readonly params: Promise<{ readonly code: string }>;
  readonly searchParams: Promise<Readonly<Record<string, string | string[] | undefined>>>;
}

/** The title of the page, in the language of the request. */
export async function generateMetadata({ params }: ReportProps): Promise<Metadata> {
  const [{ t }, { code }] = await Promise.all([requestI18n(), params]);
  return { title: `${t(textOfReport(code))} · ${t("admin.title")}` };
}

/** A report of the campus. */
export default async function CampusReportPage({ params, searchParams }: ReportProps) {
  const [{ campus }, { code }, asked] = await Promise.all([signedInAccount(), params, searchParams]);
  const [data, can] = await Promise.all([reportData(campus, code, asked), abilitiesIn(campus)]);
  if (!data) notFound();
  return <ReportView key={code} scope={campus} accounts={can.has("identity.account.read")} {...data} />;
}
