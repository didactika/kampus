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

/** The languages of the site and its time zone: which are installed, and the default one, at the campus or for the whole platform. */

import type { Metadata } from "next";
import { notFound } from "next/navigation";

import { optional } from "../../../../../api/server";
import { LanguagesEditor } from "../../../../../features/admin/languages/LanguagesEditor";
import { leveled } from "../../../../../features/admin/settings/levels";
import { signedInAccount } from "../../../../../features/session/current-account";
import { requestI18n } from "../../../../../i18n/server";
import { AVAILABLE, completenessOf, spokenOf } from "../../../../../i18n/bundles";

/** The props of the page. */
interface LanguagesProps {
  readonly searchParams: Promise<Record<string, string | string[] | undefined>>;
}

/** The title of the page, in the language of the request. */
export async function generateMetadata(): Promise<Metadata> {
  const { t } = await requestI18n();
  return { title: `${t("admin.page.languages")} · ${t("admin.title")}` };
}

/** The languages of the site. */
export default async function LanguagesPage({ searchParams }: LanguagesProps) {
  const campus = (await signedInAccount()).campus;
  const [found, site] = await Promise.all([
    leveled(campus, "customise", (await searchParams)["level"]),
    optional<{ readonly installed: readonly string[]; readonly default: string }>("/customise/languages", { installed: ["en"], default: "en" }),
  ]);
  const installed = found?.settings.find((s) => s.key === "customise.languages") ?? null;
  const fallback = found?.settings.find((s) => s.key === "customise.default_language") ?? null;
  const zone = found?.settings.find((s) => s.key === "customise.time_zone") ?? null;
  if (!found || (!installed && !fallback)) notFound();
  const spoken = spokenOf(typeof installed?.value === "string" ? installed.value.split(",").map((l) => l.trim().toLowerCase()) : site.installed);
  const chosen = typeof fallback?.value === "string" ? fallback.value.toLowerCase() : site.default;
  const current = spoken.includes(chosen) ? chosen : spoken[0]!;
  return <LanguagesEditor key={found.level.kind} level={found.level} levels={found.levels} available={AVAILABLE.map((code) => ({ code, complete: completenessOf(code) }))} installed={installed} spoken={spoken} fallback={fallback} current={current} zone={zone} />;
}
