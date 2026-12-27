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
 * What everybody handed in to an assignment, for whoever looks at it: the list, or the work of the person the address
 * names, with what comes before and after it in the list as it was asked for.
 */

import { activityHref, type ActivityPageProps, currentAccount, EmptyState, optional, requestI18n, serverApi } from "@kampus/web/host";
import { askedOf, TABLE_SIZE } from "@kampus/web/host/lists";

import { type Around, type Assignment, datesIn, EVERYBODY, ofListAddress, type Reviewing, submissionsAddress, type Workers } from "./assignment";
import { Review, Submissions } from "./lazy";

/** Where it is when nothing is around it, such as when the filter of the address does not say anything. */
const ALONE: Around = { previous: null, next: null, place: null, total: 0 };

/** Reads the first page of the list and the groups of the course, or the work of one person. */
export async function SubmissionsPage({ course, module, settings, asked: params }: ActivityPageProps) {
  const asked = askedOf(EVERYBODY, params);
  const root = `/activity_assignment/assignments/${module.id}`;
  const list = activityHref(course.id, module.id, "submissions");
  const person = typeof params["person"] === "string" ? params["person"] : null;
  const dates = datesIn(settings);
  const [{ rules, grades, moves_dates: moves }, account] = await Promise.all([serverApi<Assignment>(root), currentAccount()]);
  if (person) {
    const [reviewing, around] = await Promise.all([optional<Reviewing | null>(`${root}/submissions/${person}`, null), optional<Around>(ofListAddress(module.id, `${person}/around`, asked), ALONE)]);
    if (!reviewing) return <EmptyState icon="person_off" message={(await requestI18n()).t("activity_assignment.person_unknown")} />;
    return <Review key={reviewing.key} list={list} module={module.id} scope={module.scope} rules={rules} grades={grades && reviewing.person.account !== account?.id} own={reviewing.person.account === account?.id} reviewing={reviewing} around={around} asked={asked} dates={dates} moves={moves} />;
  }
  const address = submissionsAddress(module.id, asked)(TABLE_SIZE);
  const [page, waiting, groups] = await Promise.all([
    serverApi<Workers>(address),
    grades ? serverApi<Workers>(submissionsAddress(module.id, { ...EVERYBODY, show: "to_grade" })(TABLE_SIZE)) : null,
    optional<readonly { readonly id: string; readonly name: string }[]>(`/courses/courses/${course.id}/groups`, []),
  ]);
  return (
    <Submissions
      list={list}
      module={module.id}
      rules={rules}
      grades={grades}
      own={account?.id ?? null}
      dates={dates}
      moves={moves}
      people={{ address, page }}
      first={waiting?.items.find((one) => one.account !== account?.id)?.key ?? null}
      groups={groups.map(({ id, name }) => ({ id, name }))}
    />
  );
}
