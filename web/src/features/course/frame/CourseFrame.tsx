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

/**
 * What is around every page of a course: where it is in the catalogue, its name and the tabs of its pages, which stay
 * as the person goes from one to another. On its first page the name is the title of the page; on the others it leads
 * back to it. Whoever does not take part in the course has no tabs.
 */

import Box from "@mui/material/Box";
import Breadcrumbs from "@mui/material/Breadcrumbs";
import MuiLink from "@mui/material/Link";
import Stack from "@mui/material/Stack";
import Typography from "@mui/material/Typography";
import Link from "next/link";
import { useSelectedLayoutSegments } from "next/navigation";
import { useState, type ReactNode } from "react";

import { NavTabs, StatusBadge } from "@kampus/ui";

import type { CourseWithOwners } from "../../../api/types";
import { useI18n } from "../../../i18n/I18nProvider";
import { stateTone } from "../../admin/courses/words";
import { WithinFrame } from "../../shell/WithinFrame";
import { categoryHome, courseHome } from "../../view-as/place";
import { ViewAsDialog } from "../../view-as/LazyViewAsDialog";
import { IndexButton } from "./IndexState";
import { courseHref, type CoursePlaces, READING, placeOf } from "./tabs";

/**
 * How far a course goes past the column of the campus on a wide window, at each side: the room its index takes, so the
 * index, the name and the tabs start at one edge on every page of it.
 */
const WIDER = "calc(-1 * clamp(0px, (100vw - 1232px) / 2, 156px))";

/** The props of `CourseFrame`. */
export interface CourseFrameProps {
  readonly course: Pick<CourseWithOwners, "id" | "scope" | "full_name" | "state" | "enters">;
  /** The categories it is in, from the top. */
  readonly trail: readonly { readonly id: string; readonly name: string }[];
  readonly places: CoursePlaces;
  /** Whether the person may see it as other roles do. */
  readonly viewsAs: boolean;
  readonly children: ReactNode;
}

/** `<CourseFrame course={course} trail={trail} places={coursePlaces(can)} viewsAs>{the page}</CourseFrame>` */
export function CourseFrame({ course, trail, places, viewsAs, children }: CourseFrameProps) {
  const { t } = useI18n();
  const segments = useSelectedLayoutSegments();
  // The first page and the activities share the index of the course, in a group of pages that is no part of the address.
  const reading = segments[0] === READING;
  const parts = reading ? segments.slice(1) : segments;
  const current = placeOf(parts);
  const [viewing, setViewing] = useState(false);
  const first = parts.length === 0;
  const entry = ({ id, label, icon }: CoursePlaces["tabs"][number]) => ({ id, label: t(label), icon, href: courseHref(course.id, id) });
  return (
    <Box sx={{ marginInline: WIDER }}>
      <Box component="header" sx={{ mb: 3 }}>
        <Breadcrumbs aria-label={t("course.trail")} sx={{ typography: "body2", mb: 0.5 }}>
          <MuiLink component={Link} href="/courses" variant="body2" color="text.secondary" underline="hover">
            {t("nav.courses")}
          </MuiLink>
          {trail.map((category) => (
            <MuiLink key={category.id} component={Link} href={categoryHome(category.id)} variant="body2" color="text.secondary" underline="hover">
              {category.name}
            </MuiLink>
          ))}
        </Breadcrumbs>
        <Stack direction="row" useFlexGap sx={{ alignItems: "center", flexWrap: "wrap", columnGap: 1.5, rowGap: 0.5, mb: course.enters ? 1 : 0 }}>
          {reading && course.enters ? <IndexButton /> : null}
          {first ? (
            <Typography variant="h2" component="h1">
              {course.full_name}
            </Typography>
          ) : (
            <MuiLink component={Link} href={courseHref(course.id)} variant="h3" color="text.primary" underline="hover">
              {course.full_name}
            </MuiLink>
          )}
          {course.state === "published" ? null : <StatusBadge tone={stateTone(course.state)} label={t(`coursestate.${course.state}`)} />}
        </Stack>
        {course.enters ? (
          <NavTabs
            label={t("course.pages")}
            moreLabel={t("nav.more")}
            current={current}
            tabs={places.tabs.map(entry)}
            more={[...places.more.map(entry), ...(viewsAs ? [{ id: "view-as", label: t("viewas.action"), icon: "visibility", onSelect: () => setViewing(true) }] : [])]}
          />
        ) : null}
      </Box>
      <WithinFrame>{children}</WithinFrame>
      <ViewAsDialog open={viewing} place={{ scope: course.scope, name: course.full_name, home: courseHome(course.id) }} onClose={() => setViewing(false)} />
    </Box>
  );
}
