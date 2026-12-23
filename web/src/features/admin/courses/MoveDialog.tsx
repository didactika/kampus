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
 * Moves courses to another category, or a category under another (or to the top), chosen from the tree; each moves on
 * its own, last among its new siblings, and those that cannot move say so.
 */

import { useEffect, useState } from "react";

import { useToast } from "@kampus/ui";

import { browserApi, versioned } from "../../../api/browser";
import { each } from "../../../api/each";
import { useI18n } from "../../../i18n/I18nProvider";
import { FormDialog } from "../../shell/FormDialog";
import { CategoryPicker, TOP } from "./CategoryPicker";

/** One of what is moved, at the version the person sees. */
export interface Moved {
  readonly id: string;
  readonly version: number;
}

/** What is moved. */
export interface Moving {
  readonly kind: "course" | "category";
  readonly items: readonly Moved[];
  /** Its name when it is one, for the title. */
  readonly name?: string;
}

/** `move({ kind: "course", items }, category)`: moves each; answers how many could not. */
export async function move(subject: Moving, to: string): Promise<number> {
  const place = { at: "last" };
  // One after another, so they keep their order among their new siblings.
  const failed = await each(
    subject.items,
    ({ id, version }) =>
      subject.kind === "course"
        ? browserApi(`/courses/courses/${id}/move`, { method: "POST", headers: versioned(version), body: { category: to, place } })
        : browserApi(`/courses/categories/${id}/move`, { method: "POST", headers: versioned(version), body: { parent: to === TOP ? null : to, place } }),
    { atOnce: 1 },
  );
  return failed.length;
}

/** `<MoveDialog campus={campus} subject={moving} onClose={close} onDone={refresh} />` */
export function MoveDialog({ campus, subject, onClose, onDone }: { readonly campus: string; readonly subject: Moving | null; readonly onClose: () => void; readonly onDone: () => void }) {
  const { t } = useI18n();
  const toast = useToast();
  const [to, setTo] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  // What was chosen for something else is never where this one goes.
  useEffect(() => {
    setTo(null);
  }, [subject]);

  async function confirm() {
    if (!subject || to === null) return;
    setBusy(true);
    const failed = await move(subject, to);
    setBusy(false);
    toast(failed ? t("admin.courses.move.partial", { n: failed }) : t(`admin.courses.move.done.${subject.kind}`, { n: subject.items.length }), failed ? "danger" : "success");
    onDone();
  }

  const title = subject ? (subject.name ? t("admin.courses.move.title.one", { name: subject.name }) : t(`admin.courses.move.title.${subject.kind}`, { n: subject.items.length })) : "";
  return (
    <FormDialog open={subject !== null} title={title} lead={subject?.kind === "category" ? t("admin.courses.move.lead.category") : t("admin.courses.move.lead.course")} submit={t("admin.courses.move.do")} icon="drive_file_move" busy={busy} ready={to !== null} onSubmit={() => void confirm()} onClose={onClose}>
      {subject ? <CategoryPicker campus={campus} value={to} onChange={setTo} top={subject.kind === "category"} excluded={subject.kind === "category" ? subject.items.map((item) => item.id) : []} /> : null}
    </FormDialog>
  );
}
