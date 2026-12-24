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
 * The content of a course by section: each section folds, with how many activities it has and how far the person has
 * gone in it; each activity has the icon of its type, leads to its page, and says the state of the person on it, with a
 * button to mark it done where the person marks it themselves, or that they may not open it yet.
 */

import Accordion from "@mui/material/Accordion";
import AccordionDetails from "@mui/material/AccordionDetails";
import AccordionSummary from "@mui/material/AccordionSummary";
import Box from "@mui/material/Box";
import LinearProgress from "@mui/material/LinearProgress";
import Link from "@mui/material/Link";
import List from "@mui/material/List";
import ListItem from "@mui/material/ListItem";
import ListItemIcon from "@mui/material/ListItemIcon";
import ListItemText from "@mui/material/ListItemText";
import Stack from "@mui/material/Stack";
import Typography from "@mui/material/Typography";
import NextLink from "next/link";

import { Icon, IconTile, StatusBadge } from "@kampus/ui";
import type { ActivityState, CourseModule, Section } from "../../api/types";
import { useI18n } from "../../i18n/I18nProvider";
import { advanceOf } from "./advance";
import { STATE_TONES, isDone } from "./activity-look";
import { countOf } from "./inline";
import { Content } from "../editor/Content";
import { MarkDone } from "./MarkDone";

/** The props of `CourseOutline`. */
export interface CourseOutlineProps {
  readonly sections: readonly Section[];
  readonly modules: readonly (readonly CourseModule[])[];
  readonly progress: readonly ActivityState[];
  /** The activities that count towards progress; only they tell a state. */
  readonly tracked: readonly string[];
  /** The activities the person marks done themselves, each with whether they marked it, offered a button for it. */
  readonly marks?: readonly { readonly course_module: string; readonly marked: boolean }[];
  /** The icon of each type of activity, by its code. */
  readonly icons?: Readonly<Record<string, string>>;
  /** The text of each activity that is shown here instead of having a page, by its identifier. */
  readonly inline?: Readonly<Record<string, string>>;
  /** Whether every section starts folded. */
  readonly collapsed?: boolean;
}

/** The state of the person on an activity, and the button to mark it done where they mark it themselves. */
function Activity({ state, mark, module }: { readonly state: string | undefined; readonly mark: { readonly marked: boolean } | undefined; readonly module: CourseModule }) {
  const { t } = useI18n();
  if (!module.available) return <StatusBadge tone="neutral" label={t("activity.restricted")} />;
  const badge = state ? <StatusBadge tone={STATE_TONES[state] ?? "neutral"} label={t(`state.${state}`)} /> : null;
  if (!mark) return badge;
  return (
    <Stack direction="row" spacing={1} sx={{ alignItems: "center" }}>
      {badge}
      <MarkDone module={module.id} title={module.title} marked={mark.marked} />
    </Stack>
  );
}

/** `<CourseOutline sections={…} modules={…} progress={…} />` */
export function CourseOutline({ sections, modules, progress, tracked, marks = [], icons = {}, inline = {}, collapsed = false }: CourseOutlineProps) {
  const { t } = useI18n();
  const counts = new Set(tracked);
  const stateOf = new Map(progress.filter((p) => counts.has(p.course_module)).map((p) => [p.course_module, p.state as string]));
  return (
    <Stack spacing={1.5} component="section" aria-label={t("course.tab.content")}>
      {sections.map((section, at) => {
        const list = modules[at] ?? [];
        const { done, total } = advanceOf(list, progress, tracked);
        return (
          <Accordion key={section.id} defaultExpanded={!collapsed && at < 2} disableGutters elevation={0}>
            <AccordionSummary expandIcon={<Icon name="keyboard_arrow_down" />} sx={{ px: 2.5, py: 0.5 }}>
              <Stack direction="row" spacing={2} sx={{ alignItems: "center", flex: 1, mr: 2 }}>
                <IconTile text={String(at + 1)} />
                <Box sx={{ flex: 1, minInlineSize: 0 }}>
                  <Typography variant="h4" component="h3">
                    {section.title ?? t("course.untitled", { n: at + 1 })}
                  </Typography>
                  <Typography variant="caption" color="text.secondary">
                    {t("course.section.count", { n: countOf(list, (module) => inline[module.id] !== undefined) })}
                  </Typography>
                </Box>
                {total > 0 ? (
                  <Box sx={{ inlineSize: 120, display: { xs: "none", sm: "block" } }}>
                    <LinearProgress variant="determinate" value={(done / total) * 100} aria-label={t("course.progress.done", { done, total })} sx={{ blockSize: 8 }} />
                  </Box>
                ) : null}
              </Stack>
            </AccordionSummary>
            <AccordionDetails sx={{ px: 2.5, pt: 0 }}>
              {list.length === 0 ? (
                <Typography variant="body2" color="text.secondary">
                  {t("course.empty.section")}
                </Typography>
              ) : (
                <List disablePadding>
                  {list.map((module) => {
                    const state = stateOf.get(module.id);
                    const mark = marks.find((m) => m.course_module === module.id);
                    const text = module.available ? inline[module.id] : undefined;
                    if (text !== undefined) {
                      return (
                        <ListItem key={module.id} id={`activity-${module.id}`} disableGutters sx={{ display: "block", py: 1.5, borderTop: 1, borderColor: "divider" }}>
                          {text ? <Content html={text} sx={{ maxInlineSize: "75ch", overflowWrap: "anywhere" }} /> : <Typography color="text.secondary">{module.title}</Typography>}
                          {state || mark ? (
                            <Box sx={{ display: "flex", mt: 1 }}>
                              <Activity state={state} mark={mark} module={module} />
                            </Box>
                          ) : null}
                        </ListItem>
                      );
                    }
                    return (
                      <ListItem key={module.id} disableGutters sx={{ py: 1, borderTop: 1, borderColor: "divider" }}>
                        <ListItemIcon sx={{ minInlineSize: 48 }}>
                          <Box sx={{ display: "grid", placeItems: "center", inlineSize: 36, blockSize: 36, borderRadius: "var(--k-shape-borderRadius)", bgcolor: isDone(state) ? "success.container" : "primary.container", color: isDone(state) ? "success.onContainer" : "primary.onContainer" }}>
                            <Icon name={!module.available ? "lock" : isDone(state) ? "check" : (icons[module.type] ?? "auto_stories")} size="small" />
                          </Box>
                        </ListItemIcon>
                        <Box sx={{ flex: 1, minInlineSize: 0, display: "flex", flexWrap: "wrap", alignItems: "center", columnGap: 1.5, rowGap: 0.5 }}>
                          <ListItemText
                            primary={
                              <Link component={NextLink} href={`/courses/${section.course}/activities/${module.id}`} color="inherit" underline="hover">
                                {module.title}
                              </Link>
                            }
                            slotProps={{ primary: { variant: "subtitle1" } }}
                            sx={{ flex: "1 1 12rem", minInlineSize: 0, my: 0 }}
                          />
                          <Activity state={state} mark={mark} module={module} />
                        </Box>
                      </ListItem>
                    );
                  })}
                </List>
              )}
            </AccordionDetails>
          </Accordion>
        );
      })}
    </Stack>
  );
}
