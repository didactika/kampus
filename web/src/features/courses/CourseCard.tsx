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
 * A course in the catalogue, as a card or as a row. Its name opens it; its cover says its subject; its category and
 * the fields its catalogue chose (its code, its dates, its language, custom fields) say the rest at a glance; a course
 * not yet published or archived, or hidden, says so on its cover. Among the courses of a person it also shows how far
 * they have gone and what they can do with it.
 */

import Box from "@mui/material/Box";
import Card from "@mui/material/Card";
import CardActionArea from "@mui/material/CardActionArea";
import Stack from "@mui/material/Stack";
import Typography from "@mui/material/Typography";
import Link from "next/link";
import type { ReactNode } from "react";

import { CoverArt, Icon, StatusBadge, type StatusTone } from "@kampus/ui";

import { useI18n } from "../../i18n/I18nProvider";
import type { CatalogueItem, CatalogueLabel } from "./catalogue";
import { subjectIcon } from "./subject";

/** The tone of a state a course is not usually in. */
const UNUSUAL: Readonly<Partial<Record<CatalogueItem["state"], StatusTone>>> = {
  draft: "warning",
  archived: "neutral",
  deletion_scheduled: "danger",
};

/** The fields a card shows when its catalogue chose none. */
const USUAL: readonly CatalogueLabel[] = [
  { code: "code", label: "" },
  { code: "starts", label: "" },
  { code: "ends", label: "" },
  { code: "language", label: "" },
];

/** What a card or a row shows of a course. */
export interface CourseCardProps {
  readonly course: CatalogueItem;
  /** The fields its catalogue chose, in order; the usual ones when none. */
  readonly card: readonly CatalogueLabel[];
  /** How far the person has gone in it. */
  readonly progress?: ReactNode;
  /** What the person can do with it, beside its link and not in it. */
  readonly actions?: ReactNode;
}

/** Whether a card shows a field. */
const shows = (card: readonly CatalogueLabel[], code: string) => (card.length ? card : USUAL).some((field) => field.code === code);

/** What a course says before its name: its code, when the card shows it, and its category. */
function above(course: CatalogueItem, card: readonly CatalogueLabel[]): string {
  return [shows(card, "code") ? (course.code ?? course.short_name) : null, course.category.path.join(" / ")].filter(Boolean).join(" · ");
}

/** What a course says about its dates, its language and its custom fields. */
function Facts({ course, card }: Pick<CourseCardProps, "course" | "card">) {
  const { t, calendarDay, languageName } = useI18n();
  const from = shows(card, "starts") ? course.starts_at : null;
  const to = shows(card, "ends") ? course.ends_at : null;
  const dates = from && to ? t("course.dates", { from: calendarDay(from), to: calendarDay(to) }) : from ? t("course.starts", { date: calendarDay(from) }) : to ? t("course.ends", { date: calendarDay(to) }) : null;
  const language = shows(card, "language") ? course.language_code : null;
  const custom = card
    .filter((field) => field.code.startsWith("field."))
    .map((field) => ({ ...field, value: (course.fields as Record<string, unknown>)[field.code] }))
    .filter((field) => field.value !== null && field.value !== undefined && field.value !== "");
  if (!dates && !language && !custom.length) return null;
  return (
    <Stack direction="row" useFlexGap sx={{ flexWrap: "wrap", columnGap: 2, rowGap: 0.5, color: "text.secondary" }}>
      {dates ? (
        <Stack direction="row" spacing={0.75} sx={{ alignItems: "center" }}>
          <Icon name="event" size="small" />
          <Typography variant="caption">{dates}</Typography>
        </Stack>
      ) : null}
      {language ? (
        <Stack direction="row" spacing={0.75} sx={{ alignItems: "center" }}>
          <Icon name="translate" size="small" />
          <Typography variant="caption">{languageName(language)}</Typography>
        </Stack>
      ) : null}
      {custom.map((field) => (
        <Typography key={field.code} variant="caption">
          {t("catalogue.field", { name: field.label, value: Array.isArray(field.value) ? field.value.join(", ") : field.value === true ? t("catalogue.yes") : field.value === false ? t("catalogue.no") : String(field.value) })}
        </Typography>
      ))}
    </Stack>
  );
}

/** The badge of a course in an unusual state, or hidden. */
function State({ course }: { readonly course: CatalogueItem }) {
  const { t } = useI18n();
  const tone = UNUSUAL[course.state];
  if (tone) return <StatusBadge tone={tone} label={t(`coursestate.${course.state}`)} />;
  return course.hidden ? <StatusBadge tone="neutral" label={t("catalogue.hidden")} /> : null;
}

/** `<CourseCard course={…} card={…} />`: a course as a card of the grid. */
export function CourseCard({ course, card, progress, actions }: CourseCardProps) {
  const icon = subjectIcon(course.full_name, course.short_name, course.category.path.join(" / "));
  return (
    <Card
      sx={{
        position: "relative",
        blockSize: "100%",
        transition: (theme) => theme.transitions.create(["box-shadow", "transform"], { duration: 250 }),
        "&:hover": { boxShadow: 4, transform: "translateY(-2px)" },
        "@media (prefers-reduced-motion: reduce)": { "&:hover": { transform: "none" } },
      }}
    >
      <CardActionArea component={Link} href={`/courses/${course.id}`} sx={{ blockSize: "100%", display: "flex", flexDirection: "column", alignItems: "stretch" }}>
        <CoverArt seed={course.id} icon={icon} height={128}>
          <State course={course} />
        </CoverArt>
        <Stack spacing={1} sx={{ p: 2.5, flex: 1 }}>
          <Typography variant="overline" color="text.secondary" noWrap>
            {above(course, card)}
          </Typography>
          <Typography variant="h4" component="h3" sx={{ display: "-webkit-box", WebkitLineClamp: 2, WebkitBoxOrient: "vertical", overflow: "hidden" }}>
            {course.full_name}
          </Typography>
          {course.summary ? (
            <Typography variant="body2" color="text.secondary" sx={{ display: "-webkit-box", WebkitLineClamp: 2, WebkitBoxOrient: "vertical", overflow: "hidden" }}>
              {course.summary}
            </Typography>
          ) : null}
          <Box sx={{ flex: 1 }} />
          <Facts course={course} card={card} />
          {progress}
        </Stack>
      </CardActionArea>
      {actions ? (
        <Stack direction="row" spacing={0.75} sx={{ position: "absolute", insetInlineEnd: 12, insetBlockStart: 128 - 44 }}>
          {actions}
        </Stack>
      ) : null}
    </Card>
  );
}

/** `<CourseRow course={…} card={…} />`: a course as a row of the list. */
export function CourseRow({ course, card, progress, actions }: CourseCardProps) {
  const icon = subjectIcon(course.full_name, course.short_name, course.category.path.join(" / "));
  const row = (
    <CardActionArea component={Link} href={`/courses/${course.id}`} sx={{ display: "flex", alignItems: "center", gap: 2, p: 1.5, borderRadius: "var(--k-shape-borderRadius)", minInlineSize: 0 }}>
      <Box sx={{ inlineSize: 72, flex: "none", borderRadius: "var(--k-shape-borderRadius)", overflow: "hidden" }}>
        <CoverArt seed={course.id} height={56} />
      </Box>
      <Box sx={{ flex: 1, minInlineSize: 0 }}>
        <Typography variant="subtitle1" noWrap>
          {course.full_name}
        </Typography>
        <Typography variant="body2" color="text.secondary" noWrap>
          {above(course, card)}
        </Typography>
        {progress ? <Box sx={{ display: { md: "none" }, mt: 0.75 }}>{progress}</Box> : null}
      </Box>
      <Box sx={{ display: { xs: "none", md: "block" } }}>
        <Facts course={course} card={card} />
      </Box>
      {progress ? <Box sx={{ display: { xs: "none", md: "block" }, inlineSize: 240, flex: "none" }}>{progress}</Box> : null}
      <State course={course} />
      <Box sx={{ color: "text.secondary", display: { xs: actions ? "none" : "flex", sm: "flex" } }}>
        <Icon name={icon} />
      </Box>
    </CardActionArea>
  );
  return actions ? (
    <Stack direction="row" spacing={0.5} sx={{ alignItems: "center", pr: 1 }}>
      {row}
      {actions}
    </Stack>
  ) : (
    row
  );
}
