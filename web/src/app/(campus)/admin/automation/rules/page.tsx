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

/** The rules of the campus, read on the server. */

import type { Metadata } from "next";

import { optional } from "../../../../../api/server";
import { RulesEditor, type RuleView, type Vocabulary } from "../../../../../features/admin/automation/RulesEditor";
import { openAdmin } from "../../../../../features/admin/open-admin";
import { signedInAccount } from "../../../../../features/session/current-account";
import { requestI18n } from "../../../../../i18n/server";

/** The title of the page, in the language of the request. */
export async function generateMetadata(): Promise<Metadata> {
  const { t } = await requestI18n();
  return { title: `${t("admin.page.rules")} · ${t("admin.title")}` };
}

/** The rules of the campus. */
export default async function RulesPage() {
  await openAdmin("/admin/automation/rules");
  const campus = (await signedInAccount()).campus;
  const [rules, vocabulary] = await Promise.all([
    optional<RuleView[]>(`/customise/scopes/${campus}/rules`, []),
    optional<Vocabulary>("/customise/rule-vocabulary", { triggers: [], actions: [] }),
  ]);
  return <RulesEditor scope={campus} rules={rules} vocabulary={vocabulary} />;
}
