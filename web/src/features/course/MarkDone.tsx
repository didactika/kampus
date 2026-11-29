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

/** Marks an activity done by the person themselves, where the activity asks for that, or takes the mark back. */

import { useRouter } from "next/navigation";
import { useState } from "react";

import { Button, useToast } from "@kampus/ui";

import { browserApi } from "../../api/browser";
import { ApiError } from "../../api/problem";
import { useI18n } from "../../i18n/I18nProvider";

/** `<MarkDone module={id} title="Read me" marked={false} />` */
export function MarkDone({ module, title, marked }: { readonly module: string; readonly title: string; readonly marked: boolean }) {
  const { t } = useI18n();
  const router = useRouter();
  const toast = useToast();
  const [busy, setBusy] = useState(false);

  async function toggle() {
    setBusy(true);
    try {
      await browserApi(`/progress/course-modules/${module}/mark`, { method: marked ? "DELETE" : "PUT" });
      toast(marked ? t("course.mark.undone") : t("course.mark.done"), "success");
      router.refresh();
    } catch (error) {
      toast(error instanceof ApiError && error.status === 403 ? t("tracking.denied") : t("error.generic"), "danger");
    } finally {
      setBusy(false);
    }
  }

  return (
    <Button variant={marked ? "tonal" : "outlined"} icon={marked ? "undo" : "check"} busy={busy} aria-label={marked ? t("course.mark.undo", { name: title }) : t("course.mark.for", { name: title })} onClick={() => void toggle()}>
      {marked ? t("course.mark.take") : t("course.mark")}
    </Button>
  );
}
