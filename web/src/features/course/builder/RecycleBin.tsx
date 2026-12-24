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

/** The activities deleted from a course, each restored or removed for good, and until when it waits. */

import Stack from "@mui/material/Stack";
import { useState } from "react";

import { Button, ConfirmDialog, Row, RowList, SectionCard } from "@kampus/ui";

import { useI18n } from "../../../i18n/I18nProvider";
import { EmptyState } from "../../shell/EmptyState";
import { useAction } from "../../shell/useAction";
import { emptyFromBin, restoreModule } from "./builder-api";
import type { BinItem } from "./types";

/** `<RecycleBin items={bin} />` */
export function RecycleBin({ items }: { readonly items: readonly BinItem[] }) {
  const { t, relative } = useI18n();
  const { busy, run } = useAction({ refresh: true, otherwise: t("builder.failed") });
  const [purging, setPurging] = useState<BinItem | null>(null);
  const purge = async () => {
    if (purging && (await run(() => emptyFromBin(purging.module), { done: t("builder.purged") }))) setPurging(null);
  };
  return (
    <SectionCard icon="delete" title={t("builder.bin.items")}>
      {items.length ? (
        <RowList label={t("course.page.bin")}>
          {items.map((item) => (
            <Row
              key={item.module}
              icon="delete"
              title={item.title}
              meta={<span suppressHydrationWarning>{t("builder.bin.until", { when: relative(item.expires_at) })}</span>}
              actions={
                <Stack direction="row" spacing={0.5}>
                  <Button variant="text" size="small" icon="restore_from_trash" busy={busy} onClick={() => void run(() => restoreModule(item.module), { done: t("builder.restored") })}>
                    {t("builder.restore")}
                  </Button>
                  <Button variant="text" size="small" tone="danger" icon="delete_forever" busy={busy} onClick={() => setPurging(item)}>
                    {t("builder.purge")}
                  </Button>
                </Stack>
              }
            />
          ))}
        </RowList>
      ) : (
        <EmptyState icon="delete" message={t("builder.bin.empty")} />
      )}
      <ConfirmDialog open={purging !== null} title={t("builder.purge.title", { name: purging?.title ?? "" })} confirmLabel={t("builder.purge")} cancelLabel={t("action.cancel")} tone="danger" busy={busy} onConfirm={() => void purge()} onClose={() => setPurging(null)}>
        {t("builder.purge.lead")}
      </ConfirmDialog>
    </SectionCard>
  );
}
