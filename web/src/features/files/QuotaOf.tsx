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
 * How much the files of a person take and may take: a bar of what is used, and, for whoever manages quotas, the limit
 * changed or taken away.
 */

import LinearProgress from "@mui/material/LinearProgress";
import Stack from "@mui/material/Stack";
import Typography from "@mui/material/Typography";
import { useRouter } from "next/navigation";
import { useState } from "react";

import { Button, SectionCard, TextField, useToast } from "@kampus/ui";

import { browserApi } from "../../api/browser";
import { useI18n } from "../../i18n/I18nProvider";
import { sizeText } from "./upload";

/** A quota as the API answers it. */
export interface Quota {
  readonly used_bytes: number;
  readonly limit_bytes: number | null;
}

/** Bytes in a megabyte. */
const MB = 1024 * 1024;

/** `<QuotaOf account={id} quota={quota} editable />` */
export function QuotaOf({ account, quota, editable = false }: { readonly account: string; readonly quota: Quota; readonly editable?: boolean }) {
  const { t, language } = useI18n();
  const router = useRouter();
  const toast = useToast();
  const [limit, setLimit] = useState(quota.limit_bytes === null ? "" : String(Math.round(quota.limit_bytes / MB)));
  const [busy, setBusy] = useState(false);
  const share = quota.limit_bytes ? Math.min(1, quota.used_bytes / quota.limit_bytes) : 0;

  async function save() {
    setBusy(true);
    try {
      await browserApi(`/files/people/${account}/quota`, { method: "PUT", body: { limit_bytes: limit.trim() === "" ? null : Math.round(Number(limit) * MB) } });
      toast(t("files.quota.saved"), "success");
      router.refresh();
    } catch {
      toast(t("error.generic"), "danger");
    } finally {
      setBusy(false);
    }
  }

  return (
    <SectionCard title={t("files.quota.title")}>
      <Stack spacing={1.5}>
        <Typography variant="body2">
          {quota.limit_bytes === null ? t("files.quota.used.free", { used: sizeText(quota.used_bytes, language) }) : t("files.quota.used", { used: sizeText(quota.used_bytes, language), limit: sizeText(quota.limit_bytes, language) })}
        </Typography>
        {quota.limit_bytes !== null ? <LinearProgress variant="determinate" value={share * 100} color={share > 0.9 ? "error" : "primary"} aria-label={t("files.quota.title")} /> : null}
        {editable ? (
          <Stack direction="row" spacing={1.5} sx={{ alignItems: "flex-end" }}>
            <TextField label={t("files.quota.limit")} hint={t("files.quota.limit.hint")} type="number" width="number" value={limit} onChange={(event) => setLimit(event.target.value)} />
            <Button variant="outlined" busy={busy} onClick={() => void save()}>
              {t("files.quota.save")}
            </Button>
          </Stack>
        ) : null}
      </Stack>
    </SectionCard>
  );
}
