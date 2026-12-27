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

/**
 * The work of one person: at one side what they handed in, at the other its grade and what happened to it, and the way
 * to the one before and after in the list as it was asked for, with the keyboard as well.
 */

import Alert from "@mui/material/Alert";
import Box from "@mui/material/Box";
import IconButton from "@mui/material/IconButton";
import Stack from "@mui/material/Stack";
import Tooltip from "@mui/material/Tooltip";
import Typography from "@mui/material/Typography";
import Link from "next/link";
import { useEffect, useRef } from "react";

import { Button, Icon, SectionCard, StatusBadge } from "@kampus/ui";
import { EmptyState, ItemMenu, RichText, useI18n } from "@kampus/web/host/client";

import { type Around, type Asked, type Dates, type Reviewing, type Rules, STANDING_TONES, standingOf, submissionsHref } from "./assignment";
import { GradeForm } from "./GradeForm";
import { HandedFiles } from "./HandedFiles";
import { OwnDatesNote } from "./OwnDatesNote";
import { useOwnDates } from "./useOwnDates";
import { WhatHappened } from "./WhatHappened";

/** The props of `Review`. */
export interface ReviewProps {
  /** The address of the list. */
  readonly list: string;
  readonly module: string;
  /** The scope of the course module, where the files given back go. */
  readonly scope: string;
  readonly rules: Rules;
  /** Whether the person grades this work. */
  readonly grades: boolean;
  /** Whether it is their own. */
  readonly own: boolean;
  readonly reviewing: Reviewing;
  readonly around: Around;
  /** What was asked of the list. */
  readonly asked: Asked;
  /** The dates of the assignment itself, and whether they may give this person others. */
  readonly dates: Dates;
  readonly moves: boolean;
}

/** `<Review list={address} module={id} scope={scope} rules={rules} grades own={false} reviewing={work} around={around} asked={asked} />` */
export function Review({ list, module, scope, rules, grades, own, reviewing, around, asked, dates, moves }: ReviewProps) {
  const { t, date, number } = useI18n();
  const { person, active, state, work, due_at: due, mark, history } = reviewing;
  const standing = standingOf({ state, to_grade: reviewing.to_grade, graded_at: mark?.graded_at });
  const others = useOwnDates(module, dates, moves);
  const address = (key: string) => submissionsHref(list, asked, key);
  const previous = useRef<HTMLAnchorElement>(null);
  const next = useRef<HTMLAnchorElement>(null);

  // The links are pressed, so what is not saved is asked about as with the pointer.
  useEffect(() => {
    const press = (event: KeyboardEvent) => {
      if (!event.altKey || event.ctrlKey || event.metaKey || (event.key !== "PageUp" && event.key !== "PageDown")) return;
      event.preventDefault();
      (event.key === "PageUp" ? previous : next).current?.click();
    };
    window.addEventListener("keydown", press);
    return () => window.removeEventListener("keydown", press);
  }, []);

  const way = (one: Around["next"], to: "previous" | "next") => {
    const icon = <Icon name={to === "previous" ? "chevron_left" : "chevron_right"} />;
    return one ? (
      <Tooltip title={t(`activity_assignment.${to}`, { name: one.name })}>
        <IconButton component={Link} ref={to === "previous" ? previous : next} href={address(one.key)} aria-label={t(`activity_assignment.${to}`, { name: one.name })} aria-keyshortcuts={to === "previous" ? "Alt+PageUp" : "Alt+PageDown"}>
          {icon}
        </IconButton>
      </Tooltip>
    ) : (
      <IconButton disabled aria-label={t(`activity_assignment.${to}.none`)}>
        {icon}
      </IconButton>
    );
  };

  return (
    <Stack spacing={2}>
      <Stack direction="row" useFlexGap sx={{ flexWrap: "wrap", alignItems: "center", gap: 1 }}>
        <Button component={Link} href={submissionsHref(list, asked)} variant="text" icon="arrow_back" sx={{ ml: -1.5 }}>
          {t("activity_assignment.all")}
        </Button>
        <Box sx={{ flex: 1 }} />
        {around.place ? (
          <Typography variant="body2" color="text.secondary">
            {t("activity_assignment.place", { place: number(around.place), total: number(around.total) })}
          </Typography>
        ) : null}
        <Stack direction="row" component="nav" aria-label={t("activity_assignment.around")}>
          {way(around.previous, "previous")}
          {way(around.next, "next")}
        </Stack>
      </Stack>
      <Box sx={{ display: "grid", gridTemplateColumns: { xs: "minmax(0, 1fr)", lg: "minmax(0, 1fr) minmax(18rem, 22rem)" }, gap: 3, alignItems: "start" }}>
        <SectionCard
          title={person.name}
          icon="person"
          lead={
            <span suppressHydrationWarning>
              {work?.handed_in_at && state === "submitted" ? t("activity_assignment.when", { date: date(work.handed_in_at) }) : ""}
              {due ? `${work?.handed_in_at && state === "submitted" ? " · " : ""}${t("activity_assignment.due", { date: date(due) })}` : ""}
            </span>
          }
          actions={
            <>
              <StatusBadge tone={STANDING_TONES[standing]} label={t(`activity_assignment.standing.${standing}`)} />
              {work?.late ? <StatusBadge tone="danger" label={t("activity_assignment.late")} /> : null}
              {active ? null : <StatusBadge tone="neutral" label={t("activity_assignment.left.course")} />}
              <ItemMenu label={t("activity_assignment.actions.of", { name: person.name })} actions={others.actions({ ...reviewing, name: person.name })} />
            </>
          }
        >
          <OwnDatesNote own={reviewing.own_dates} reason />
          {work ? (
            <Stack spacing={2.5}>
              {state === "returned" && work.returned_note ? <Alert severity="info">{t("activity_assignment.returned.note", { note: work.returned_note })}</Alert> : null}
              {work.text ? (
                <Stack spacing={1}>
                  <RichText html={work.text} sx={{ maxInlineSize: "75ch", overflowWrap: "anywhere" }} />
                  <Typography variant="caption" color="text.secondary">
                    {t("activity_assignment.words", { n: work.words })}
                  </Typography>
                </Stack>
              ) : null}
              {work.files.length ? <HandedFiles label={t("activity_assignment.files")} files={work.files} seen /> : null}
              {rules.asks_declaration && work.declared ? (
                <Typography variant="body2" color="text.secondary">
                  {t("activity_assignment.declared")}
                </Typography>
              ) : null}
            </Stack>
          ) : (
            <EmptyState icon={state ? "edit_note" : "inbox"} message={t(state ? "activity_assignment.hidden" : "activity_assignment.nothing")} />
          )}
        </SectionCard>
        <Stack spacing={3} sx={{ position: { lg: "sticky" }, top: { lg: 88 } }}>
          <GradeForm list={submissionsHref(list, asked)} next={around.next ? address(around.next.key) : null} module={module} scope={scope} rules={rules} grades={grades} own={own} reviewing={reviewing} />
          {history.length ? <WhatHappened history={history} /> : null}
        </Stack>
      </Box>
      {others.dialog}
    </Stack>
  );
}
