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

/** The exports of the grades of a course: one asked for, made in the background, and each downloaded once it is ready. */

import FormControlLabel from "@mui/material/FormControlLabel";
import Stack from "@mui/material/Stack";
import Switch from "@mui/material/Switch";
import Typography from "@mui/material/Typography";
import { useRouter } from "next/navigation";
import { useState } from "react";

import { Button, RowList, Row, SectionCard, StatusBadge } from "@kampus/ui";

import { browserApi } from "../../../api/browser";
import { useI18n } from "../../../i18n/I18nProvider";
import { useAction } from "../../shell/useAction";
import { usePolling } from "../../shell/usePolling";
import type { ExportView } from "./types";

/** Every how long the exports on their way are looked at again, in milliseconds. */
const EVERY = 4_000;

/** `<ExportsPanel course={id} exports={exports} />` */
export function ExportsPanel({ course, exports }: { readonly course: string; readonly exports: readonly ExportView[] }) {
  const { t, relative } = useI18n();
  const router = useRouter();
  const { busy, run } = useAction();
  const [inactive, setInactive] = useState(false);

  // An export is made in the background: the page is read again until none is on its way.
  const waiting = exports.some((item) => item.state === "pending");
  usePolling(async () => router.refresh(), waiting ? EVERY : null);

  const ask = () => run(() => browserApi(`/records/courses/${course}/exports`, { method: "POST", body: { include_inactive: inactive } }), { done: t("grades.export.asked"), refresh: true });

  const download = (file: string) =>
    run(async () => {
      const signed = await browserApi<{ readonly url: string }>(`/files/files/${file}/url`, { method: "POST" });
      window.location.assign(signed.url);
    });

  return (
    <SectionCard
      title={t("grades.exports")}
      lead={t("grades.exports.lead")}
      actions={
        <Stack direction="row" spacing={1} sx={{ alignItems: "center" }}>
          <FormControlLabel control={<Switch checked={inactive} onChange={(event) => setInactive(event.target.checked)} />} label={t("grades.export.inactive")} />
          <Button variant="filled" icon="download" busy={busy} onClick={() => void ask()}>
            {t("grades.export.ask")}
          </Button>
        </Stack>
      }
    >
      {exports.length ? (
        <RowList label={t("grades.exports")}>
          {exports.map((item) => (
            <Row
              key={item.id}
              icon="table_view"
              title={<span suppressHydrationWarning>{t("grades.export.of", { when: relative(item.created_at) })}</span>}
              meta={item.error ?? undefined}
              actions={
                item.file ? (
                  <Button variant="tonal" size="small" icon="download" onClick={() => void download(item.file!)}>
                    {t("grades.export.download")}
                  </Button>
                ) : (
                  <StatusBadge label={t(`grades.export.state.${item.state}`)} tone={item.state === "failed" ? "danger" : item.state === "expired" ? "neutral" : "info"} />
                )
              }
            />
          ))}
        </RowList>
      ) : (
        <Typography color="text.secondary">{t("grades.exports.none")}</Typography>
      )}
    </SectionCard>
  );
}
