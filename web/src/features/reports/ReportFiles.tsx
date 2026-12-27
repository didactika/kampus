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

/** The files of a report the person asked for or is sent: each downloaded once it is written, for as long as it is kept. */

import { useRouter } from "next/navigation";

import { Button, Row, RowList, SectionCard, StatusBadge } from "@kampus/ui";

import { useI18n } from "../../i18n/I18nProvider";
import { downloadUrl } from "../files/signed-url";
import { useAction } from "../shell/useAction";
import { usePolling } from "../shell/usePolling";
import type { ReportExport } from "./types";

/** Every how long the files on their way are looked at again, in milliseconds. */
const EVERY = 4_000;

/** `<ReportFiles files={files} />` */
export function ReportFiles({ files }: { readonly files: readonly ReportExport[] }) {
  const { t, date, day } = useI18n();
  const router = useRouter();
  const { busy, run } = useAction();
  usePolling(async () => router.refresh(), files.some((file) => file.state === "pending") ? EVERY : null);
  if (!files.length) return null;
  const about = ({ state, rows, expires_at }: ReportExport) => {
    if (state !== "completed") return undefined;
    return <span suppressHydrationWarning>{[t("reports.files.rows", { n: rows ?? 0 }), ...(expires_at ? [t("reports.files.until", { date: day(expires_at) })] : [])].join(" · ")}</span>;
  };
  return (
    <SectionCard icon="download" title={t("reports.files")} lead={t("reports.files.lead")}>
      <RowList label={t("reports.files")}>
        {files.map((item) => (
          <Row
            key={item.id}
            icon="table_view"
            title={<span suppressHydrationWarning>{t(item.sent ? "reports.files.sent" : "reports.files.of", { date: date(item.created_at) })}</span>}
            meta={about(item)}
            actions={
              item.file ? (
                <Button variant="tonal" size="small" icon="download" busy={busy} onClick={() => void run(async () => window.location.assign(await downloadUrl(item.file!)))}>
                  {t("reports.files.download")}
                </Button>
              ) : (
                <StatusBadge label={t(`reports.files.${item.state}`)} tone={item.state === "failed" ? "danger" : "info"} />
              )
            }
          />
        ))}
      </RowList>
    </SectionCard>
  );
}
