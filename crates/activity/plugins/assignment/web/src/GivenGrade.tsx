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

"use client";

/** The grade of a piece of work as its author reads it, with what was said and the files given back. */

import Stack from "@mui/material/Stack";
import Typography from "@mui/material/Typography";

import { SectionCard, StatusBadge } from "@kampus/ui";
import { RichText, useI18n } from "@kampus/web/host/client";

import type { Given, Rules } from "./assignment";
import { HandedFiles } from "./HandedFiles";

/** `<GivenGrade grade={mine.grade} rules={rules} />` */
export function GivenGrade({ grade, rules }: { readonly grade: Given; readonly rules: Rules }) {
  const { t, number } = useI18n();
  const { max_grade: max, pass_grade: pass } = rules;
  const { value, feedback, files } = grade;
  return (
    <SectionCard icon="grading" title={t(max ? "activity_assignment.given" : "activity_assignment.given.words")}>
      <Stack spacing={2}>
        {value && max ? (
          <Stack direction="row" useFlexGap sx={{ alignItems: "center", flexWrap: "wrap", gap: 1.5 }}>
            <Typography variant="h2" component="p">
              {t("activity_assignment.grade.of", { value: number(value), max: number(max) })}
            </Typography>
            {pass ? <StatusBadge tone={Number(value) >= Number(pass) ? "success" : "danger"} label={t(Number(value) >= Number(pass) ? "activity_assignment.passed" : "activity_assignment.not_passed", { pass: number(pass) })} /> : null}
          </Stack>
        ) : null}
        {feedback ? <RichText html={feedback} sx={{ maxInlineSize: "75ch", overflowWrap: "anywhere" }} /> : null}
        {files.length ? <HandedFiles label={t("activity_assignment.feedback.files")} files={files} /> : null}
        {!feedback && !files.length ? (
          <Typography variant="body2" color="text.secondary">
            {t("activity_assignment.given.nothing")}
          </Typography>
        ) : null}
      </Stack>
    </SectionCard>
  );
}
