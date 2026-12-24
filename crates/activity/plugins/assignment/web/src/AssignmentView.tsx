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

/**
 * What an assignment shows inside the page the campus gives it: at the top where the person stands or, for whoever looks
 * at the work of others, how everybody does; then the grade they were given, what is asked for and their work.
 */

import Card from "@mui/material/Card";
import CardContent from "@mui/material/CardContent";
import Stack from "@mui/material/Stack";

import { activityHref, type ActivityProps, Content, currentAccount, optional, serverApi } from "@kampus/web/host";
import { TABLE_SIZE } from "@kampus/web/host/lists";

import { type Assignment, type Dates, EVERYBODY, submissionsAddress, submissionsHref, type Workers } from "./assignment";
import { GivenGrade, HowTheyStand, MyWork, WhereYouStand } from "./parts";

/** Reads the assignment as the person finds it. */
export async function AssignmentView({ course, module, settings }: ActivityProps) {
  const [{ rules, mine, counts, grades }, account] = await Promise.all([serverApi<Assignment>(`/activity_assignment/assignments/${module.id}`), currentAccount()]);
  // Whoever looks at the work of others has nothing to hand in, unless they did.
  const own = mine && (!counts || mine.work) ? mine : null;
  const list = activityHref(course.id, module.id, "submissions");
  const nothing: Dates = {};
  const queue = { ...EVERYBODY, show: "to_grade" };
  const [dates, waiting] = await Promise.all([
    own && account ? optional<Dates>(`/activities/course-modules/${module.id}/effective-values/${account.id}`, nothing) : nothing,
    grades && counts?.to_grade ? optional<Workers | null>(submissionsAddress(module.id, queue)(TABLE_SIZE), null) : null,
  ]);
  const next = waiting?.items.find((one) => one.account !== account?.id);
  const about = typeof settings["about"] === "string" ? settings["about"].trim() : "";
  return (
    <Stack spacing={3}>
      {counts ? <HowTheyStand counts={counts} list={list} grade={next ? submissionsHref(list, queue, next.key) : null} /> : null}
      {own ? <WhereYouStand mine={own} rules={rules} dates={dates} /> : null}
      {own?.grade ? <GivenGrade grade={own.grade} rules={rules} /> : null}
      {about ? (
        <Card>
          <CardContent sx={{ p: { xs: 2.5, md: 4 }, "&:last-child": { pb: { xs: 2.5, md: 4 } } }}>
            <Content html={about} sx={{ maxInlineSize: "75ch", overflowWrap: "anywhere" }} />
          </CardContent>
        </Card>
      ) : null}
      {own ? <MyWork module={module.id} scope={module.scope} mine={own} rules={rules} opens={dates.opens_at ?? null} /> : null}
    </Stack>
  );
}
