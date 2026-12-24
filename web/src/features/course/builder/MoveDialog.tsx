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

/** The section a course module goes to, for whoever does not drag it there. */

import { useEffect, useState } from "react";

import { SelectField } from "@kampus/ui";

import type { CourseModule } from "../../../api/types";
import { useI18n } from "../../../i18n/I18nProvider";
import { FormDialog } from "../../shell/FormDialog";

/** The props of `MoveDialog`. */
export interface MoveDialogProps {
  /** The course module; closed without one. */
  readonly module: CourseModule | null;
  /** The sections of the course, by name. */
  readonly sections: readonly { readonly id: string; readonly name: string }[];
  readonly busy: boolean;
  readonly onMove: (section: string) => void;
  readonly onClose: () => void;
}

/** `<MoveDialog module={module} sections={sections} busy={busy} onMove={(section) => …} onClose={close} />` */
export function MoveDialog({ module, sections, busy, onMove, onClose }: MoveDialogProps) {
  const { t } = useI18n();
  const [to, setTo] = useState("");
  const others = sections.filter((section) => section.id !== module?.section);
  useEffect(() => setTo(""), [module?.id]);
  return (
    <FormDialog open={module !== null} title={module ? t("builder.move.title", { name: module.title }) : ""} submit={t("builder.move.do")} busy={busy} ready={to !== ""} onSubmit={() => onMove(to)} onClose={onClose}>
      <SelectField label={t("builder.move.where")} value={to} onChange={setTo} options={others.map((section) => ({ value: section.id, label: section.name }))} />
    </FormDialog>
  );
}
