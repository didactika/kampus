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

/** The activities and materials of a course by type, each with its section and the state of the person on it. */

import MuiLink from "@mui/material/Link";
import Stack from "@mui/material/Stack";
import Link from "next/link";

import { Row, RowList, SectionCard, StatusBadge } from "@kampus/ui";

import { activityHref } from "../../../host/activity";
import { useI18n } from "../../../i18n/I18nProvider";
import { EmptyState } from "../../shell/EmptyState";
import { PageHeader } from "../../shell/PageHeader";
import { STATE_TONES } from "../activity-look";

/** The activities of a type. */
export interface ActivityGroup {
  readonly code: string;
  readonly name: string;
  readonly icon: string;
  readonly items: readonly {
    readonly id: string;
    readonly title: string;
    readonly section: string;
    readonly available: boolean;
    readonly hidden: boolean;
    /** The state of the person on it; none when it asks for nothing or they keep no progress. */
    readonly state: string | null;
  }[];
}

/** `<ActivityIndex course={id} groups={groups} />` */
export function ActivityIndex({ course, groups }: { readonly course: string; readonly groups: readonly ActivityGroup[] }) {
  const { t } = useI18n();
  return (
    <Stack spacing={2.5}>
      <PageHeader title={t("course.page.activities")} />
      {groups.length ? (
        groups.map((group) => (
          <SectionCard key={group.code} icon={group.icon} title={group.name}>
            <RowList label={group.name}>
              {group.items.map((item) => (
                <Row
                  key={item.id}
                  title={
                    <MuiLink component={Link} href={activityHref(course, item.id)} color="inherit" underline="hover">
                      {item.title}
                    </MuiLink>
                  }
                  meta={item.section}
                  actions={
                    item.hidden ? (
                      <StatusBadge tone="neutral" label={t("builder.hidden")} />
                    ) : !item.available ? (
                      <StatusBadge tone="neutral" label={t("activity.restricted")} />
                    ) : item.state ? (
                      <StatusBadge tone={STATE_TONES[item.state] ?? "neutral"} label={t(`state.${item.state}`)} />
                    ) : undefined
                  }
                />
              ))}
            </RowList>
          </SectionCard>
        ))
      ) : (
        <EmptyState icon="task_alt" message={t("course.activities.none")} />
      )}
    </Stack>
  );
}
