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
 * The index of a course beside its content and its activities: the sections with their activities, how far the person is
 * on each and the one that is open. It stays in sight as the page scrolls, and on a narrow page opens over it.
 */

import Box from "@mui/material/Box";
import ButtonBase from "@mui/material/ButtonBase";
import Collapse from "@mui/material/Collapse";
import Drawer from "@mui/material/Drawer";
import ListItemButton from "@mui/material/ListItemButton";
import Stack from "@mui/material/Stack";
import Typography from "@mui/material/Typography";
import Link from "next/link";
import { useParams } from "next/navigation";
import { useEffect, useId, useRef, useState, type ReactNode } from "react";

import { Icon, VisuallyHidden } from "@kampus/ui";

import { activityHref } from "../../../host/activity";
import { useI18n } from "../../../i18n/I18nProvider";
import { isDone } from "../activity-look";
import type { IndexedActivity, IndexedSection } from "./index-data";
import { INDEX_ID, useIndex } from "./IndexState";

/** The width of the index, in pixels, and the room between it and the page. */
const WIDTH = 288;
const ROOM = 24;

/** What an activity shows before its name: whether it may be opened, and how far the person is when it asks for something. */
function Mark({ activity }: { readonly activity: IndexedActivity }) {
  const { t } = useI18n();
  const [icon, color, text] = !activity.available
    ? (["lock", "text.secondary", t("activity.restricted")] as const)
    : activity.state === null
      ? ([null, null, null] as const)
      : ([isDone(activity.state) ? "check_circle" : "radio_button_unchecked", isDone(activity.state) ? "success.main" : "text.secondary", t(`state.${activity.state}`)] as const);
  return (
    <Box component="span" sx={{ display: "inline-flex", inlineSize: 20, flex: "none", color }}>
      {icon ? <Icon name={icon} size="small" /> : null}
      {text ? <VisuallyHidden>{`${text}: `}</VisuallyHidden> : null}
    </Box>
  );
}

/** A section with its activities, folded and unfolded by its name. */
function Unit({ course, section, name, open, onGo }: { readonly course: string; readonly section: IndexedSection; readonly name: string; readonly open: string | undefined; readonly onGo: () => void }) {
  const { t } = useI18n();
  const [shown, setShown] = useState(true);
  const id = useId();
  return (
    <Box component="li" sx={{ marginInlineStart: section.depth * 1.5 }}>
      <ButtonBase onClick={() => setShown(!shown)} aria-expanded={shown} aria-controls={id} sx={{ inlineSize: "100%", justifyContent: "flex-start", gap: 0.5, py: 0.75, px: 0.5, borderRadius: "var(--k-shape-borderRadius)", textAlign: "start", "&:hover": { bgcolor: "action.hover" } }}>
        <Icon name={shown ? "keyboard_arrow_down" : "chevron_right"} size="small" />
        <Typography component="span" variant="subtitle2" sx={{ minInlineSize: 0, overflowWrap: "anywhere" }}>
          {name}
        </Typography>
      </ButtonBase>
      <Collapse in={shown} id={id}>
        <Box component="ul" aria-label={name} sx={{ listStyle: "none", m: 0, p: 0, pb: 0.5 }}>
          {section.activities.map((activity) => (
            <li key={activity.id}>
              <ListItemButton component={Link} href={activityHref(course, activity.id)} selected={activity.id === open} aria-current={activity.id === open ? "page" : undefined} onClick={onGo} sx={{ gap: 1, alignItems: "flex-start", py: 0.75, px: 1, borderRadius: "var(--k-shape-borderRadius)" }}>
                <Mark activity={activity} />
                <Typography component="span" variant="body2" sx={{ minInlineSize: 0, overflowWrap: "anywhere", fontWeight: activity.id === open ? 600 : undefined, color: activity.hidden || !activity.available ? "text.secondary" : undefined }}>
                  {activity.title}
                  {activity.hidden ? ` (${t("course.index.hidden")})` : ""}
                </Typography>
              </ListItemButton>
            </li>
          ))}
        </Box>
      </Collapse>
    </Box>
  );
}

/** The props of `CourseIndex`. */
export interface CourseIndexProps {
  readonly course: string;
  readonly sections: readonly IndexedSection[];
  /** The page beside it. */
  readonly children: ReactNode;
}

/** `<CourseIndex course={id} sections={indexOf(…)}>{the page}</CourseIndex>` */
export function CourseIndex({ course, sections, children }: CourseIndexProps) {
  const { t } = useI18n();
  const { beside, over, setOver } = useIndex();
  const { module } = useParams<{ readonly module?: string }>();
  const panel = useRef<HTMLElement>(null);

  // The activity that is open is in sight in a long index, without moving the page.
  useEffect(() => {
    const current = panel.current?.querySelector<HTMLElement>('[aria-current="page"]');
    if (!panel.current || !current) return;
    const [around, own] = [panel.current.getBoundingClientRect(), current.getBoundingClientRect()];
    if (own.top < around.top || own.bottom > around.bottom) panel.current.scrollTop += own.top - around.top - around.height / 2;
  }, [module, beside]);

  const list = (onGo: () => void) => (
    <>
      <Typography component="h2" variant="overline" color="text.secondary" sx={{ px: 1 }}>
        {t("course.index")}
      </Typography>
      <Box component="ul" sx={{ listStyle: "none", m: 0, p: 0 }}>
        {sections.map((section, at) => (
          <Unit key={section.id} course={course} section={section} name={section.title ?? t("course.untitled", { n: at + 1 })} open={module} onGo={onGo} />
        ))}
      </Box>
    </>
  );
  return (
    <Stack direction="row" sx={{ alignItems: "flex-start" }}>
      {beside ? (
        <Box
          ref={panel}
          component="nav"
          id={INDEX_ID}
          aria-label={t("course.index")}
          sx={{
            display: { xs: "none", lg: "block" },
            flex: "none",
            inlineSize: WIDTH,
            // On a page wider than its content the index takes the room beside it, and the content keeps its width.
            marginInlineStart: `calc(-1 * clamp(0px, (100vw - 1200px) / 2, ${WIDTH + ROOM}px))`,
            marginInlineEnd: `${ROOM}px`,
            position: "sticky",
            top: 88,
            maxBlockSize: "calc(100dvh - 104px)",
            overflowY: "auto",
            p: 1,
            border: 1,
            borderColor: "divider",
            borderRadius: "var(--k-shape-large)",
            bgcolor: "background.paper",
          }}
        >
          {list(() => undefined)}
        </Box>
      ) : null}
      <Drawer open={over} onClose={() => setOver(false)} sx={{ display: { lg: "none" } }}>
        <Box component="nav" aria-label={t("course.index")} sx={{ inlineSize: 320, maxInlineSize: "85vw", p: 1.5, pt: 2 }}>
          {list(() => setOver(false))}
        </Box>
      </Drawer>
      <Box sx={{ flex: 1, minInlineSize: 0 }}>{children}</Box>
    </Stack>
  );
}
