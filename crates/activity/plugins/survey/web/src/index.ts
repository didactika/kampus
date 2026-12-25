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

/** The survey, as the web client registers it: its code, its view and its pages of questions, results and responses. */

import { type ActivityPlugin, type ActivityProps, optional } from "@kampus/web/host";

import { QuestionsPage } from "./QuestionsPage";
import { ResponsesPage } from "./ResponsesPage";
import { ResultsPage } from "./ResultsPage";
import type { Survey } from "./survey";
import { SurveyView } from "./SurveyView";

/** Whether something is so of a survey as the person finds it. */
const when = (is: (survey: Survey) => boolean) => async ({ module }: ActivityProps) => {
  const survey = await optional<Survey | null>(`/activity_survey/surveys/${module.id}`, null);
  return survey !== null && is(survey);
};

/** The type of activity of this plugin. */
export const activity: ActivityPlugin = {
  code: "activity_survey",
  render: SurveyView,
  pages: [
    { code: "questions", label: "activity_survey.questions", icon: "list_alt", offered: when((survey) => survey.edits), render: QuestionsPage },
    { code: "results", label: "activity_survey.results", icon: "bar_chart", offered: when((survey) => survey.reviews || survey.results === "shown" || survey.results === "too_few"), render: ResultsPage },
    { code: "responses", label: "activity_survey.responses", icon: "fact_check", offered: when((survey) => survey.reviews), render: ResponsesPage },
  ],
};
