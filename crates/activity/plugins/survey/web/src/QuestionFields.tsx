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

/** What is written of a question: its text, what its kind has, whether it has to be answered and when it is asked. */

import Box from "@mui/material/Box";
import Checkbox from "@mui/material/Checkbox";
import FormControlLabel from "@mui/material/FormControlLabel";
import IconButton from "@mui/material/IconButton";
import Stack from "@mui/material/Stack";
import Tooltip from "@mui/material/Tooltip";
import Typography from "@mui/material/Typography";
import { useEffect, useRef } from "react";

import { Button, Icon, moved, OrderButtons, SelectField, TextField } from "@kampus/ui";
import { ContentEditor, identifier, useI18n } from "@kampus/web/host/client";

import { numberOf, type Question } from "./survey";

/** The most options of a question, and the longest texts. */
const MOST = 100;
const LONGEST = { question: 1000, option: 300 } as const;

/** The props of `QuestionFields`. */
export interface QuestionFieldsProps {
  readonly question: Question;
  /** The questions before it with options, on which it may depend. */
  readonly before: readonly Question[];
  /** The scope of the activity, where the files of a note go. */
  readonly scope: string;
  readonly disabled: boolean;
  readonly onWrite: (part: Partial<Question>) => void;
}

/** `<QuestionFields question={question} before={[]} scope={scope} disabled={false} onWrite={write} />` */
export function QuestionFields({ question, before, scope, disabled, onWrite }: QuestionFieldsProps) {
  const { t } = useI18n();
  const { kind, depends } = question;
  const asked = kind !== "section" && kind !== "note";
  const tick = (key: "required" | "several" | "long") => (
    <FormControlLabel label={t(`activity_survey.field.${key}`)} disabled={disabled} control={<Checkbox checked={question[key] === true} onChange={(_, on) => onWrite({ [key]: on })} />} />
  );
  const bound = (key: "min" | "max") => (
    <TextField label={t(`activity_survey.field.${key}`)} width="short" disabled={disabled} defaultValue={question[key] == null ? "" : String(question[key])} inputProps={{ inputMode: "decimal", maxLength: 20 }} onChange={(event) => onWrite({ [key]: numberOf(event.target.value) })} />
  );
  return (
    <Stack spacing={2}>
      {kind === "note" ? (
        <ContentEditor value={question.content ?? ""} onChange={(content) => onWrite({ content })} label={t("activity_survey.kind.note")} scope={scope} />
      ) : (
        <TextField label={t(kind === "section" ? "activity_survey.field.title" : "activity_survey.field.text")} value={question.text ?? ""} disabled={disabled} multiline onChange={(event) => onWrite({ text: event.target.value })} inputProps={{ maxLength: LONGEST.question }} />
      )}
      {question.options?.length ? <Options question={question} disabled={disabled} onWrite={onWrite} /> : null}
      {kind === "number" ? (
        <Stack direction="row" spacing={2}>
          {bound("min")}
          {bound("max")}
        </Stack>
      ) : null}
      {asked ? (
        <Stack direction="row" useFlexGap sx={{ flexWrap: "wrap", columnGap: 2 }}>
          {tick("required")}
          {kind === "choice" ? tick("several") : null}
          {kind === "text" ? tick("long") : null}
        </Stack>
      ) : null}
      <SelectField
        label={t("activity_survey.field.depends")}
        width="long"
        disabled={disabled || before.length === 0}
        value={depends ? `${depends.question} ${depends.option}` : ""}
        onChange={(value) => {
          const [on, option] = value.split(" ");
          onWrite({ depends: on && option ? { question: on, option } : null });
        }}
        options={[{ value: "", label: t("activity_survey.depends.always") }, ...before.flatMap((one) => (one.options ?? []).map((option) => ({ value: `${one.id} ${option.id}`, label: option.text || "…", group: t("activity_survey.depends.group", { name: one.text ?? "" }) })))]}
      />
    </Stack>
  );
}

/** The options of a question, with the value of each in a rating. */
function Options({ question, disabled, onWrite }: Pick<QuestionFieldsProps, "question" | "disabled" | "onWrite">) {
  const { t } = useI18n();
  const options = question.options ?? [];
  const rating = question.kind === "rating";
  const list = useRef<HTMLUListElement>(null);
  const added = useRef(false);
  // An option just added is where the person goes on writing.
  useEffect(() => {
    if (added.current) list.current?.lastElementChild?.querySelector<HTMLElement>("input")?.focus();
    added.current = false;
  }, [options.length]);
  const add = () => {
    added.current = true;
    onWrite({ options: [...options, { id: identifier(), text: "", value: rating ? String(options.length + 1) : null }] });
  };
  const write = (id: string, part: { readonly text?: string; readonly value?: string }) => onWrite({ options: options.map((option) => (option.id === id ? { ...option, ...part } : option)) });
  return (
    <Stack spacing={1} sx={{ alignItems: "flex-start" }}>
      <Typography variant="body2" sx={{ fontWeight: 600 }}>
        {t(rating ? "activity_survey.field.scale" : "activity_survey.field.options")}
      </Typography>
      <Box ref={list} component="ul" sx={{ listStyle: "none", m: 0, p: 0, display: "grid", gap: 1, inlineSize: "100%", maxInlineSize: "44rem" }}>
        {options.map((option, at) => (
          <Stack
            key={option.id}
            component="li"
            direction="row"
            spacing={1}
            sx={{ alignItems: "flex-end" }}
            onKeyDown={(event) => {
              if (event.key !== "Enter" || (event.target as Element).tagName !== "INPUT") return;
              event.preventDefault();
              if (at === options.length - 1 && options.length < MOST) add();
            }}
          >
            <TextField label={t("activity_survey.option.n", { n: at + 1 })} value={option.text} disabled={disabled} onChange={(event) => write(option.id, { text: event.target.value })} inputProps={{ maxLength: LONGEST.option }} />
            {rating ? (
              <Box sx={{ inlineSize: "7rem", flex: "none" }}>
                <TextField label={t("activity_survey.option.value")} defaultValue={option.value == null ? "" : String(option.value)} disabled={disabled} onChange={(event) => write(option.id, { value: numberOf(event.target.value) ?? "" })} inputProps={{ inputMode: "decimal", maxLength: 12 }} />
              </Box>
            ) : null}
            <Box sx={{ display: { xs: "none", sm: "flex" }, pb: 0.5 }}>
              <OrderButtons index={at} count={options.length} disabled={disabled} onMove={(by) => onWrite({ options: moved(options, at, by) })} labels={{ up: t("activity_survey.up"), down: t("activity_survey.down") }} names={{ up: t("activity_survey.option.up", { n: at + 1 }), down: t("activity_survey.option.down", { n: at + 1 }) }} />
            </Box>
            <Tooltip title={t("activity_survey.delete")}>
              <Box component="span" sx={{ pb: 0.5 }}>
                <IconButton size="small" disabled={disabled || options.length <= 2} aria-label={t("activity_survey.option.delete", { n: at + 1 })} onClick={() => onWrite({ options: options.filter((one) => one.id !== option.id) })}>
                  <Icon name="delete" size="small" />
                </IconButton>
              </Box>
            </Tooltip>
          </Stack>
        ))}
      </Box>
      <Button variant="outlined" size="small" icon="add" disabled={disabled || options.length >= MOST} onClick={add}>
        {t("activity_survey.option.add")}
      </Button>
    </Stack>
  );
}
