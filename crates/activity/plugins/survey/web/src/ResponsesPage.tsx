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
// @package   kampus-activity-survey
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

/** What each person answered: by name in a survey that has them, and one after another in an anonymous one. */

import { type ActivityPageProps, optional, serverApi } from "@kampus/web/host";
import { askedOf, TABLE_SIZE } from "@kampus/web/host/lists";

import { People } from "./People";
import { ResponseList } from "./ResponseList";
import { EVERYBODY, type Group, peopleAddress, type Respondents, type Responses, responsesAddress, type Survey } from "./survey";
import { TooFew } from "./TooFew";

/** Reads the first page of the people, or of the responses. */
export async function ResponsesPage({ course, module, asked }: ActivityPageProps) {
  const survey = await serverApi<Survey>(`/activity_survey/surveys/${module.id}`);
  if (survey.anonymous) {
    if (survey.results === "too_few") return <TooFew />;
    const address = responsesAddress(module.id)(TABLE_SIZE);
    return <ResponseList module={module.id} survey={survey} served={{ address, page: await serverApi<Responses>(address) }} />;
  }
  const address = peopleAddress(module.id, askedOf(EVERYBODY, asked))(TABLE_SIZE);
  const [page, groups] = await Promise.all([
    serverApi<Respondents>(address),
    optional<readonly Group[]>(`/courses/courses/${course.id}/groups`, []),
  ]);
  return <People module={module.id} survey={survey} people={{ address, page }} groups={groups.map(({ id, name }) => ({ id, name }))} />;
}
