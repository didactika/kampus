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

"use client";

/** A question with the field its kind needs: options to mark, a scale, a number or a text. */

import Box from "@mui/material/Box";
import Checkbox from "@mui/material/Checkbox";
import FormControlLabel from "@mui/material/FormControlLabel";
import FormHelperText from "@mui/material/FormHelperText";
import Radio from "@mui/material/Radio";
import Stack from "@mui/material/Stack";
import Typography from "@mui/material/Typography";

import { Button, TextField } from "@kampus/ui";
import { useI18n } from "@kampus/web/host/client";

import type { Question, Written } from "./survey";

/** The longest answer in one line and in several. */
const LONGEST = { line: 500, text: 10_000 } as const;

/** The props of `Field`. */
export interface FieldProps {
  readonly question: Question;
  readonly written: Written;
  /** What is wrong with it, if anything. */
  readonly problem: string | undefined;
  readonly disabled: boolean;
  readonly onWrite: (part: Partial<Written>) => void;
}

/** `<Field question={question} written={written} problem={undefined} disabled={false} onWrite={write} />` */
export function Field({ question, written, problem, disabled, onWrite }: FieldProps) {
  const { t, number } = useI18n();
  const id = `question-${question.id}`;
  const { min, max } = question;
  const options = question.options ?? [];
  const rating = question.kind === "rating";
  const range =
    question.kind !== "number" || (min == null && max == null)
      ? ""
      : t(min == null ? "activity_survey.range.to" : max == null ? "activity_survey.range.from" : "activity_survey.range", { min: number(Number(min)), max: number(Number(max)) });
  const Mark = question.several ? Checkbox : Radio;
  const mark = (option: string) =>
    onWrite({ options: !question.several ? [option] : written.options.includes(option) ? written.options.filter((one) => one !== option) : [...written.options, option] });
  return (
    <Box
      component="fieldset"
      id={id}
      tabIndex={-1}
      aria-describedby={options.length && (problem || question.several) ? `${id}-help` : undefined}
      sx={{ border: 0, m: 0, p: 0, minInlineSize: 0, outline: "none" }}
    >
      <Typography component="legend" variant="subtitle1" sx={{ p: 0, mb: 1, fontWeight: 600, overflowWrap: "anywhere", maxInlineSize: "75ch" }}>
        {question.text}
        {question.required ? (
          <Typography component="span" variant="body2" color="text.secondary">
            {" "}
            {t("activity_survey.required")}
          </Typography>
        ) : null}
      </Typography>
      {question.kind === "text" ? (
        <TextField
          label={t("activity_survey.answer")}
          multiline={question.long}
          {...(question.long ? { minRows: 4 } : {})}
          value={written.text}
          disabled={disabled}
          {...(problem ? { error: problem } : {})}
          onChange={(event) => onWrite({ text: event.target.value })}
          inputProps={{ maxLength: question.long ? LONGEST.text : LONGEST.line }}
        />
      ) : null}
      {question.kind === "number" ? (
        <TextField label={range || t("activity_survey.answer")} width="short" value={written.number} disabled={disabled} {...(problem ? { error: problem } : {})} onChange={(event) => onWrite({ number: event.target.value })} inputProps={{ inputMode: "decimal", maxLength: 20 }} />
      ) : null}
      {options.length ? (
        <Stack direction={{ xs: "column", sm: rating ? "row" : "column" }} useFlexGap sx={{ flexWrap: "wrap", columnGap: rating ? 2 : 0 }}>
          {options.map((option) => (
            <FormControlLabel
              key={option.id}
              label={option.text}
              disabled={disabled}
              sx={{ mr: 0, alignItems: "flex-start", "& .MuiFormControlLabel-label": { py: 1, overflowWrap: "anywhere", minInlineSize: 0 } }}
              control={<Mark name={id} value={option.id} checked={written.options.includes(option.id)} onChange={() => mark(option.id)} />}
            />
          ))}
        </Stack>
      ) : null}
      {options.length && !question.several && !question.required && written.options.length ? (
        <Button variant="text" size="small" icon="undo" disabled={disabled} onClick={() => onWrite({ options: [] })}>
          {t("activity_survey.clear")}
        </Button>
      ) : null}
      {options.length && (problem || question.several) ? (
        <FormHelperText id={`${id}-help`} error={Boolean(problem)} role={problem ? "alert" : undefined}>
          {problem || t("activity_survey.several.hint")}
        </FormHelperText>
      ) : null}
    </Box>
  );
}
