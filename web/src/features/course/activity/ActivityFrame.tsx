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
 * What is around every activity, whatever its type, inside the frame of its course: its name and type, the tabs of its
 * pages and, on its first page, the state of the person on it, its dates and limits as they apply to them, the mark they
 * make when they complete it themselves, and the activities before and after it.
 */

import Box from "@mui/material/Box";
import Button from "@mui/material/Button";
import Chip from "@mui/material/Chip";
import Stack from "@mui/material/Stack";
import Link from "next/link";
import type { ReactNode } from "react";

import { Icon, IconTile, NavTabs, StatusBadge } from "@kampus/ui";

import type { ActivityValues } from "../../../api/types";
import { activityHref } from "../../../host/activity";
import { useI18n } from "../../../i18n/I18nProvider";
import { PageHeader } from "../../shell/PageHeader";
import { MarkDone } from "../MarkDone";
import { STATE_TONES } from "../activity-look";
import type { Neighbour } from "./neighbours";
import type { ActivityPlaces } from "./places";

/** The props of `ActivityFrame`. */
export interface ActivityFrameProps {
  readonly course: { readonly id: string; readonly full_name: string };
  readonly module: { readonly id: string; readonly title: string };
  /** The name of its type and its icon. */
  readonly type: { readonly name: string; readonly icon: string };
  /** The name of its section, when it has one. */
  readonly section: string | null;
  /** The state of the person on it, when they have one. */
  readonly state: string | null;
  /** Whether the person marked it, where they mark it themselves. */
  readonly marked: boolean | null;
  /** Its dates and limits as they apply to the person. */
  readonly values: ActivityValues | null;
  readonly previous: Neighbour | null;
  readonly next: Neighbour | null;
  /** The pages the person is offered; there are no tabs when it is only the activity. */
  readonly places: ActivityPlaces;
  /** The one open; the activity itself when none is. */
  readonly page?: string;
  readonly children: ReactNode;
}

/** The dates of an activity, in the order they come, each with its text and its icon. */
const DATES = [
  ["opens_at", "activity.opens", "event"],
  ["due_at", "activity.due", "event"],
  ["cutoff_at", "activity.cutoff", "event"],
  ["closes_at", "activity.closes", "event"],
] as const;

/** `<ActivityFrame course={…} module={…} …>{the activity}</ActivityFrame>` */
export function ActivityFrame({ course, module, type, section, state, marked, values, previous, next, places, page = "", children }: ActivityFrameProps) {
  const { t, date } = useI18n();
  const facts = [
    ...DATES.flatMap(([key, text, icon]) => (values?.[key] ? [{ key, icon, label: t(text, { date: date(values[key]) }) }] : [])),
    ...(values?.time_limit_seconds ? [{ key: "time", icon: "schedule", label: t("activity.time", { n: Math.ceil(values.time_limit_seconds / 60) }) }] : []),
    ...(values?.attempts ? [{ key: "attempts", icon: "refresh", label: t("activity.attempts", { n: values.attempts }) }] : []),
  ];
  const beside = (one: Neighbour | null, way: "previous" | "next") =>
    one ? (
      <Button
        component={Link}
        href={activityHref(course.id, one.id)}
        variant="outlined"
        {...(way === "previous" ? { startIcon: <Icon name="arrow_back" size="small" /> } : { endIcon: <Icon name="arrow_forward" size="small" /> })}
        aria-label={t(`activity.${way}`, { name: one.title })}
        sx={{ maxInlineSize: { xs: "100%", sm: "48%" }, marginInlineStart: way === "next" ? "auto" : 0 }}
      >
        <Box component="span" sx={{ overflow: "hidden", textOverflow: "ellipsis", whiteSpace: "nowrap" }}>
          {one.title}
        </Box>
      </Button>
    ) : null;
  const tab = ({ id, label, icon }: ActivityPlaces["tabs"][number]) => ({ id, label: t(label), icon, href: activityHref(course.id, module.id, id || undefined) });
  const own = page === "";
  return (
    <>
      <Box sx={{ mb: 2 }}>
        <PageHeader
          title={module.title}
          lead={[type.name, section].filter(Boolean).join(" · ")}
          leading={<IconTile name={type.icon} size="large" />}
          actions={own && marked !== null ? <MarkDone module={module.id} title={module.title} marked={marked} /> : undefined}
        />
      </Box>
      {places.tabs.length + places.more.length > 1 ? (
        <Box sx={{ mb: 3 }}>
          <NavTabs dense label={t("activity.pages")} moreLabel={t("nav.more")} current={page} tabs={places.tabs.map(tab)} more={places.more.map(tab)} />
        </Box>
      ) : null}
      {own && (state || facts.length) ? (
        <Stack direction="row" useFlexGap sx={{ flexWrap: "wrap", alignItems: "center", gap: 1, mb: 3 }}>
          {state ? <StatusBadge tone={STATE_TONES[state] ?? "neutral"} label={t(`state.${state}`)} /> : null}
          {facts.map((fact) => (
            <Chip key={fact.key} variant="outlined" icon={<Icon name={fact.icon} size="small" />} label={fact.label} suppressHydrationWarning />
          ))}
        </Stack>
      ) : null}
      {children}
      {own && (previous || next) ? (
        <Stack component="nav" aria-label={t("activity.around")} direction={{ xs: "column", sm: "row" }} spacing={1.5} sx={{ mt: 4 }}>
          {beside(previous, "previous")}
          {beside(next, "next")}
        </Stack>
      ) : null}
    </>
  );
}
