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
 * An activity or a material of a course as a person opens it: what it holds, whether they have done it, and the way to
 * the one before and the one after it.
 */

import Button from "@mui/material/Button";
import Stack from "@mui/material/Stack";
import Typography from "@mui/material/Typography";
import Card from "@mui/material/Card";
import CardContent from "@mui/material/CardContent";
import Link from "next/link";
import type { ReactNode } from "react";

import { Icon, StatusBadge } from "@kampus/ui";

import type { CourseModule } from "../../../api/types";
import { useI18n } from "../../../i18n/I18nProvider";
import { RichText } from "../../editor/RichText";
import type { FileView } from "../../files/upload";
import { EmptyState } from "../../shell/EmptyState";
import { PageHeader } from "../../shell/PageHeader";
import { STATE_TONES } from "../activity-look";
import { MarkDone } from "../MarkDone";
import { MaterialFile } from "./MaterialFile";
import type { Neighbour } from "./neighbours";
import { RecordView } from "./RecordView";

/** The props of `ModulePage`. */
export interface ModulePageProps {
  readonly course: { readonly id: string; readonly full_name: string };
  /** The title of its section, when it has one. */
  readonly section: string | null;
  readonly module: CourseModule;
  /** The file it holds, when its type keeps one. */
  readonly file: FileView | null;
  /** The state of the person on it, when it counts towards their progress. */
  readonly state: string | undefined;
  /** Whether the person marks it done themselves, and whether they did. */
  readonly mark: { readonly marked: boolean } | undefined;
  readonly before: Neighbour | null;
  readonly after: Neighbour | null;
}

/** What an activity shows, by its type; the module that declares a type adds its view here. */
const VIEWS: Readonly<Record<string, (props: ModulePageProps, empty: ReactNode) => ReactNode>> = {
  "activities.page": ({ module }, empty) => {
    const html = module.settings["content"];
    return typeof html === "string" && html ? <RichText html={html} sx={{ maxInlineSize: "75ch", overflowWrap: "anywhere" }} /> : empty;
  },
  "activities.file": ({ file }) => <MaterialFile file={file} />,
};

/** The way to another activity of the course. */
function Way({ to, course, next = false }: { readonly to: Neighbour | null; readonly course: string; readonly next?: boolean }) {
  const { t } = useI18n();
  if (!to) return <span />;
  const icon = <Icon name={next ? "arrow_forward" : "arrow_back"} size="small" />;
  return (
    <Button component={Link} href={`/courses/${course}/modules/${to.id}`} variant="outlined" startIcon={next ? undefined : icon} endIcon={next ? icon : undefined} aria-label={t(next ? "activity.next" : "activity.previous", { name: to.title })} sx={{ maxInlineSize: "100%" }}>
      <Typography component="span" variant="inherit" noWrap>
        {to.title}
      </Typography>
    </Button>
  );
}

/** `<ModulePage course={course} module={module} … />` */
export function ModulePage(props: ModulePageProps) {
  const { course, section, module, state, mark, before, after } = props;
  const { t } = useI18n();
  const view = VIEWS[module.type];
  const empty = <EmptyState icon="description" message={t("activity.empty")} />;
  return (
    <>
      {module.available ? <RecordView module={module.id} state={state} /> : null}
      <PageHeader
        title={module.title}
        lead={section}
        back={{ href: `/courses/${course.id}`, label: course.full_name }}
        actions={
          state || (mark && module.available) ? (
            <Stack direction="row" spacing={1.5} sx={{ alignItems: "center", flexWrap: "wrap" }}>
              {state ? <StatusBadge tone={STATE_TONES[state] ?? "neutral"} label={t(`state.${state}`)} /> : null}
              {mark && module.available ? <MarkDone module={module.id} title={module.title} marked={mark.marked} /> : null}
            </Stack>
          ) : undefined
        }
      />
      <Card>
        <CardContent sx={{ p: { xs: 2.5, md: 4 }, "&:last-child": { pb: { xs: 2.5, md: 4 } } }}>
          {!module.available ? <EmptyState icon="lock" message={t("activity.locked")} /> : view ? view(props, empty) : <EmptyState icon="extension" message={t("activity.unknown")} />}
        </CardContent>
      </Card>
      {before || after ? (
        <Stack component="nav" aria-label={t("activity.ways")} direction={{ xs: "column", sm: "row" }} spacing={2} sx={{ mt: 3, justifyContent: "space-between" }}>
          <Way to={before} course={course.id} />
          <Way to={after} course={course.id} next />
        </Stack>
      ) : null}
    </>
  );
}
