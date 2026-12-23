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
 * The question before a category of grades is deleted. Its records are not deleted with it: they move first to the
 * category above, with their grades, and the dialog says so. What cannot move is named, with what to do about it.
 */

import Typography from "@mui/material/Typography";
import { useRouter } from "next/navigation";

import { ConfirmDialog } from "@kampus/ui";

import { browserApi, versioned } from "../../../api/browser";
import { useI18n } from "../../../i18n/I18nProvider";
import { useAction } from "../../shell/useAction";
import { removalOf } from "./category-removal";
import type { CategoryView, RecordView } from "./types";

/** The props of `CategoryRemovalDialog`. */
export interface CategoryRemovalDialogProps {
  /** The category to delete, or null while closed. */
  readonly category: CategoryView | null;
  /** The name of the category above, where its records go. */
  readonly above: string;
  readonly records: readonly RecordView[];
  readonly categories: readonly CategoryView[];
  readonly onClose: () => void;
}

/** `<CategoryRemovalDialog category={removing} above={name} records={records} categories={categories} onClose={close} />` */
export function CategoryRemovalDialog({ category, above, records, categories, onClose }: CategoryRemovalDialogProps) {
  const { t } = useI18n();
  const router = useRouter();
  const { busy, run } = useAction({ words: { "records.category_not_empty": t("grades.setup.delete.category.held"), "records.locked": t("grades.setup.locked") } });
  const { moving, categories: within, locked } = category ? removalOf(category, records, categories) : { moving: [], categories: [], locked: [] };
  const ready = within.length === 0 && locked.length === 0;

  async function remove(gone: CategoryView) {
    const done = await run(
      async () => {
        // One after another, so they keep their order at the end of the category above.
        for (const record of moving) await browserApi(`/records/records/${record.id}/move`, { method: "POST", body: { category: gone.parent, place: { at: "last" } } });
        await browserApi(`/records/record-categories/${gone.id}`, { method: "DELETE", headers: versioned(gone.version) });
      },
      { done: t("grades.setup.deleted") },
    );
    if (done) onClose();
    // Some records may have moved before the one that failed.
    router.refresh();
  }

  return (
    <ConfirmDialog
      open={category !== null}
      title={t("grades.setup.delete.title", { name: category?.name ?? "" })}
      confirmLabel={t(moving.length ? "grades.setup.delete.category.move" : "grades.setup.delete")}
      cancelLabel={t("action.cancel")}
      tone="danger"
      busy={busy}
      ready={ready}
      onConfirm={() => category && void remove(category)}
      onClose={onClose}
    >
      {within.length ? <Typography>{t("grades.setup.delete.category.within", { names: within.join(", ") })}</Typography> : null}
      {locked.length ? <Typography>{t("grades.setup.delete.category.locked", { names: locked.join(", ") })}</Typography> : null}
      {ready ? <Typography>{moving.length ? t("grades.setup.delete.category.moving", { n: moving.length, name: above }) : t("grades.setup.delete.category.lead")}</Typography> : null}
    </ConfirmDialog>
  );
}
