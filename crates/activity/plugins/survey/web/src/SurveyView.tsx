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

/** What a survey shows inside the page the campus gives it: what it is about, and its questions to answer or to look at. */

import Card from "@mui/material/Card";
import CardContent from "@mui/material/CardContent";
import Stack from "@mui/material/Stack";

import { type ActivityProps, activityHref, Content, serverApi } from "@kampus/web/host";

import { Form } from "./Form";
import type { Survey } from "./survey";

/** The text of a setting, or nothing. */
const textOf = (value: unknown): string => (typeof value === "string" ? value.trim() : "");

/** Reads the survey as the person finds it. */
export async function SurveyView({ course, module, settings }: ActivityProps) {
  const survey = await serverApi<Survey>(`/activity_survey/surveys/${module.id}`);
  const about = textOf(settings["about"]);
  const thanks = textOf(settings["thanks"]);
  const answered = survey.times > 0;
  return (
    <Card>
      <CardContent sx={{ p: { xs: 2.5, md: 4 }, "&:last-child": { pb: { xs: 2.5, md: 4 } } }}>
        <Stack spacing={3}>
          {about ? <Content html={about} sx={{ maxInlineSize: "75ch", overflowWrap: "anywhere" }} /> : null}
          <Form
            module={module.id}
            title={module.title}
            survey={survey}
            links={{ questions: activityHref(course.id, module.id, "questions"), results: activityHref(course.id, module.id, "results") }}
            thanks={answered && thanks ? <Content html={thanks} sx={{ maxInlineSize: "75ch", overflowWrap: "anywhere" }} /> : null}
            notes={Object.fromEntries(survey.questions.filter((one) => one.kind === "note").map((one) => [one.id, <Content key={one.id} html={one.content ?? ""} sx={{ maxInlineSize: "75ch", overflowWrap: "anywhere" }} />]))}
          />
        </Stack>
      </CardContent>
    </Card>
  );
}
