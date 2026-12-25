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

/**
 * Answering a survey: its questions a section at a time, each asked only to whoever it is for, with what is written kept
 * while they write and sent at the end. Whoever only prepares it or reads its results tries it here, and nothing is sent.
 */

import Alert from "@mui/material/Alert";
import Stack from "@mui/material/Stack";
import Typography from "@mui/material/Typography";
import { type ReactNode, useEffect, useMemo, useRef, useState } from "react";

import { Button } from "@kampus/ui";
import { ApiError, browserApi, EmptyState, useAction, useI18n } from "@kampus/web/host/client";

import { answersOf, BLANK, problemOf, stepsOf, type Question, type Survey, type Writing, writingOf, type Written } from "./survey";
import { Field } from "./Field";

/** How long after the last change what is written is kept, in milliseconds. */
const PAUSE = 1500;

/** The props of `Form`. */
export interface FormProps {
  readonly module: string;
  /** What the activity is called. */
  readonly title: string;
  readonly survey: Survey;
  /** Where its questions are written and its results are seen. */
  readonly links: { readonly questions: string; readonly results: string };
  /** What is told to whoever answered. */
  readonly thanks: ReactNode;
  /** The notes between its questions, already drawn. */
  readonly notes: Readonly<Record<string, ReactNode>>;
}

/** `<Form module={id} title={title} survey={survey} links={links} thanks={thanks} notes={notes} />` */
export function Form({ module, title, survey, links, thanks, notes }: FormProps) {
  const { t, date } = useI18n();
  const { questions, times, window } = survey;
  const preview = !survey.may_answer && times === 0 && (survey.edits || survey.reviews);
  const [open, setOpen] = useState(times === 0 || survey.draft_at != null);
  useEffect(() => setOpen(times === 0 || survey.draft_at != null), [times, survey.answered_at, survey.draft_at]);

  if (questions.length === 0) {
    return (
      <EmptyState
        icon="assignment_turned_in"
        message={t(window === "early" && !survey.edits ? "activity_survey.early" : "activity_survey.empty")}
        action={survey.edits ? <Button variant="filled" icon="edit" href={links.questions}>{t("activity_survey.write")}</Button> : undefined}
      />
    );
  }
  const asking = preview || (survey.may_answer && open);
  return (
    <Stack spacing={3}>
      {preview ? <Alert severity="info">{t("activity_survey.preview")}</Alert> : null}
      {!preview && window === "early" ? <Alert severity="info">{t("activity_survey.early")}</Alert> : null}
      {!preview && window === "closed" ? <Alert severity="info">{t("activity_survey.closed")}</Alert> : null}
      {times > 0 && !asking ? (
        <Stack spacing={2}>
          <Alert severity="success">
            <span suppressHydrationWarning>{t(survey.several && times > 1 ? "activity_survey.answered.times" : "activity_survey.answered", { n: times, when: survey.answered_at ? date(survey.answered_at) : "" })}</span>
          </Alert>
          {thanks}
          <Stack direction="row" useFlexGap sx={{ flexWrap: "wrap", gap: 1 }}>
            {survey.may_answer ? (
              <Button variant="tonal" icon={survey.several ? "add" : "edit"} onClick={() => setOpen(true)}>
                {t(survey.several ? "activity_survey.again" : "activity_survey.change")}
              </Button>
            ) : null}
            {survey.results === "shown" ? (
              <Button variant="text" icon="bar_chart" href={links.results}>
                {t("activity_survey.results.see")}
              </Button>
            ) : null}
          </Stack>
        </Stack>
      ) : null}
      {asking ? (
        <>
          {preview ? null : (
            <Typography variant="body2" color="text.secondary">
              {t(survey.anonymous ? "activity_survey.anonymous.told" : "activity_survey.named.told")}
            </Typography>
          )}
          <Steps key={survey.version} module={module} title={title} survey={survey} preview={preview} notes={notes} />
        </>
      ) : null}
    </Stack>
  );
}

/** The questions, a section at a time. */
function Steps({ module, title, survey, preview, notes }: Omit<FormProps, "links" | "thanks"> & { readonly preview: boolean }) {
  const { t } = useI18n();
  const { questions } = survey;
  const [writing, setWriting] = useState<Writing>(() => writingOf(survey.mine));
  const [at, setAt] = useState(0);
  const [wrong, setWrong] = useState<Readonly<Record<string, string>>>({});
  const [kept, setKept] = useState(survey.draft_at != null);
  const top = useRef<HTMLFormElement>(null);
  const { busy, run } = useAction({
    refresh: true,
    words: {
      "activity_survey.answered": t("activity_survey.failed.answered"),
      "activity_survey.closed": t("activity_survey.closed"),
      "activity_survey.not_open": t("activity_survey.early"),
      "activity_survey.answers_invalid": t("activity_survey.failed.answers"),
    },
  });
  const steps = useMemo(() => stepsOf(questions, writing), [questions, writing]);
  const here = Math.min(at, steps.length - 1);
  const step = steps[here];
  const last = here === steps.length - 1;
  const asked = steps.flatMap((one) => one.questions);

  // What is written is kept a while after the last change, or at once when the person leaves. It is not told when it cannot
  // be: sending it will tell why.
  const pending = useRef<{ readonly timer: ReturnType<typeof setTimeout>; readonly save: () => void } | null>(null);
  const saving = useRef<Promise<void>>(Promise.resolve());
  const forget = () => {
    if (pending.current) clearTimeout(pending.current.timer);
    pending.current = null;
  };
  useEffect(() => {
    const leave = () => {
      const save = pending.current?.save;
      forget();
      save?.();
    };
    const hidden = () => {
      if (document.visibilityState === "hidden") leave();
    };
    document.addEventListener("visibilitychange", hidden);
    return () => {
      document.removeEventListener("visibilitychange", hidden);
      leave();
    };
  }, []);
  const keep = (next: Writing) => {
    if (preview) return;
    forget();
    setKept(false);
    const save = () => {
      pending.current = null;
      const answers = answersOf(questions, next).filter((answer) => answer.options?.length || answer.number != null || answer.text != null);
      saving.current = browserApi(`/activity_survey/surveys/${module}/draft`, { method: "PUT", body: { answers } }).then(
        () => setKept(true),
        () => setKept(false),
      );
    };
    pending.current = { timer: setTimeout(save, PAUSE), save };
  };
  const write = (question: string, part: Partial<Written>) => {
    const next = { ...writing, [question]: { ...(writing[question] ?? BLANK), ...part } };
    setWriting(next);
    keep(next);
    setWrong(({ [question]: _, ...others }) => others);
  };
  const go = (to: number) => {
    setAt(to);
    top.current?.scrollIntoView({ block: "start" });
  };
  /** Tells what is wrong with some questions, by question, and goes to the first one; answers whether nothing is. */
  const right = (problems: Readonly<Record<string, string>>): boolean => {
    setWrong(problems);
    const first = steps.findIndex((one) => one.questions.some((question) => problems[question.id]));
    if (first < 0) return true;
    if (first !== here) go(first);
    const question = steps[first]?.questions.find((one) => problems[one.id]);
    if (question) setTimeout(() => document.getElementById(`question-${question.id}`)?.focus());
    return false;
  };
  const check = (some: readonly Question[]) =>
    right(
      Object.fromEntries(
        some.flatMap((question) => {
          const problem = problemOf(question, writing[question.id]);
          return problem ? [[question.id, t(`activity_survey.wrong.${problem}`)]] : [];
        }),
      ),
    );
  const send = async () => {
    if (!check(asked)) return;
    forget();
    await run(
      async () => {
        // A draft that is on its way goes first: after the answers it would be another.
        await saving.current;
        try {
          await browserApi(`/activity_survey/surveys/${module}/responses`, { method: "POST", body: { answers: answersOf(asked, writing) } });
        } catch (failure) {
          if (failure instanceof ApiError) right(Object.fromEntries(failure.fields.map(({ field, rule }) => [field, t(rule === "required" ? "activity_survey.wrong.required" : "activity_survey.wrong.other")])));
          throw failure;
        }
      },
      { done: t("activity_survey.sent") },
    );
  };

  if (!step) return null;
  return (
    <Stack
      ref={top}
      component="form"
      method="post"
      noValidate
      aria-label={title}
      spacing={3}
      sx={{ scrollMarginBlockStart: 96 }}
      onSubmit={(event) => {
        event.preventDefault();
        if (!last) {
          if (check(step.questions)) go(here + 1);
        } else if (!preview) void send();
      }}
    >
      {steps.length > 1 || step.section?.text ? (
        <Stack spacing={0.5}>
          {steps.length > 1 ? (
            <Typography variant="body2" color="text.secondary">
              {t("activity_survey.step", { n: here + 1, total: steps.length })}
            </Typography>
          ) : null}
          {step.section?.text ? (
            <Typography variant="h3" component="h2" sx={{ overflowWrap: "anywhere" }}>
              {step.section.text}
            </Typography>
          ) : null}
        </Stack>
      ) : null}
      {step.questions.map((question) =>
        question.kind === "note" ? (
          <div key={question.id}>{notes[question.id]}</div>
        ) : (
          <Field key={question.id} question={question} written={writing[question.id] ?? BLANK} problem={wrong[question.id]} disabled={busy} onWrite={(part) => write(question.id, part)} />
        ),
      )}
      <Stack direction="row" useFlexGap sx={{ flexWrap: "wrap", gap: 1, alignItems: "center" }}>
        {steps.length > 1 ? (
          <Button variant="outlined" icon="arrow_back" disabled={here === 0 || busy} onClick={() => go(here - 1)}>
            {t("activity_survey.previous")}
          </Button>
        ) : null}
        {last ? (
          <Button type="submit" variant="filled" icon="send" busy={busy} disabled={preview}>
            {t("activity_survey.send")}
          </Button>
        ) : (
          <Button type="submit" variant="filled" icon="arrow_forward">
            {t("activity_survey.next")}
          </Button>
        )}
        <Typography variant="body2" color="text.secondary" aria-live="polite">
          {kept && !preview ? t("activity_survey.kept") : ""}
        </Typography>
      </Stack>
    </Stack>
  );
}
