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

/** What a learner reads first of an assignment: where their work stands, how much time is left and their grade. */

import { StatusBadge } from "@kampus/ui";
import { useI18n } from "@kampus/web/host/client";

import { type Dates, type Mine, ownStanding, type Rules, STANDING_TONES, timeLeft } from "./assignment";
import { Strip } from "./Strip";

/** The props of `WhereYouStand`. */
export interface WhereYouStandProps {
  readonly mine: Mine;
  readonly rules: Rules;
  readonly dates: Dates;
}

/** `<WhereYouStand mine={mine} rules={rules} dates={dates} />` */
export function WhereYouStand({ mine, rules, dates }: WhereYouStandProps) {
  const { t, date, number } = useI18n();
  const standing = ownStanding(mine);
  const when = standing === "graded" ? mine.grade?.graded_at : standing === "submitted" || standing === "late" ? mine.work?.handed_in_at : null;
  const max = rules.max_grade;
  const value = mine.grade?.value;

  /** How much is left, while there is something to do. */
  const left = (): string | null => {
    const now = Date.now();
    const told = (until: string, key: string) => {
      const time = timeLeft(until, now);
      return time ? t(`activity_assignment.left.${key}.${time.unit}`, { n: time.n }) : null;
    };
    if (mine.closed === "not_open") return dates.opens_at ? told(dates.opens_at, "opens") : null;
    if (mine.closed) return null;
    if (!dates.due_at) return t("activity_assignment.left.no_date");
    return told(dates.due_at, "due") ?? t("activity_assignment.left.late");
  };
  const time = left();

  return (
    <Strip
      label={t("activity_assignment.standing")}
      facts={[
        {
          label: t("activity_assignment.standing"),
          value: (
            <>
              <StatusBadge tone={STANDING_TONES[standing]} label={t(`activity_assignment.standing.${standing}`)} />
              {when ? (
                <span suppressHydrationWarning style={{ fontWeight: 400 }}>
                  {date(when)}
                </span>
              ) : null}
            </>
          ),
        },
        ...(time ? [{ label: t("activity_assignment.left"), value: <span suppressHydrationWarning>{time}</span> }] : []),
        ...(max
          ? [
              {
                label: t("activity_assignment.grade"),
                value: value ? t("activity_assignment.grade.of", { value: number(value), max: number(max) }) : t("activity_assignment.grade.max", { max: number(max) }),
              },
            ]
          : []),
      ]}
    />
  );
}
