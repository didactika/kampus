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
// @package   kampus-activity-assignment
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

"use client";

/** How everybody stands in an assignment, for whoever looks at their work, and the way to the work that waits. */

import Link from "next/link";

import { Button } from "@kampus/ui";
import { useI18n } from "@kampus/web/host/client";

import type { Counts } from "./assignment";
import { Strip } from "./Strip";

/** The props of `HowTheyStand`. */
export interface HowTheyStandProps {
  readonly counts: Counts;
  /** The address of the list. */
  readonly list: string;
  /** The address of the first work that waits for a grade, for whoever grades. */
  readonly grade: string | null;
}

/** `<HowTheyStand counts={counts} list={address} grade={address} />` */
export function HowTheyStand({ counts, list, grade }: HowTheyStandProps) {
  const { t, number } = useI18n();
  return (
    <Strip
      label={t("activity_assignment.everybody")}
      facts={[
        { label: t("activity_assignment.everybody.handed_in"), value: t("activity_assignment.everybody.of", { done: number(counts.handed_in), total: number(counts.expected) }) },
        { label: t("activity_assignment.everybody.to_grade"), value: number(counts.to_grade) },
      ]}
      action={
        grade ? (
          <Button component={Link} href={grade} variant="filled" icon="grading">
            {t("activity_assignment.grade.go")}
          </Button>
        ) : (
          <Button component={Link} href={list} variant="outlined" icon="inbox">
            {t("activity_assignment.submissions.go")}
          </Button>
        )
      }
    />
  );
}
