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
 * What a survey adds up to: how many people answered, with a reminder for the rest, and a card for each question with how
 * many times each option was chosen, how its numbers spread or what was written to it.
 */

import Alert from "@mui/material/Alert";
import Box from "@mui/material/Box";
import Stack from "@mui/material/Stack";
import Typography from "@mui/material/Typography";
import { useState } from "react";

import { Button, ConfirmDialog, PillSelect, SectionCard, Tally } from "@kampus/ui";
import { browserApi, EmptyState, Failure, useAction, useI18n, useRead } from "@kampus/web/host/client";

import { asks, type Group, type Participation, type Question, type QuestionResults, type Results as Added, type Survey } from "./survey";
import { Texts } from "./Texts";

/** The props of `Results`. */
export interface ResultsProps {
  readonly module: string;
  readonly survey: Survey;
  /** What everybody's responses add up to. */
  readonly served: Added;
  /** How many took part, for whoever reads the responses. */
  readonly participation: Participation | null;
  /** The groups of the course, in a survey with names. */
  readonly groups: readonly Group[];
}

/** `<Results module={id} survey={survey} served={results} participation={participation} groups={groups} />` */
export function Results({ module, survey, served, participation, groups }: ResultsProps) {
  const { t } = useI18n();
  const path = `/activity_survey/surveys/${module}`;
  const [group, setGroup] = useState("");
  const { data, reading, failure, again } = useRead<Added>(group ? `${path}/results?group=${group}` : null);
  const results = group ? data : served;
  const question = (id: string) => survey.questions.find((one) => one.id === id);
  return (
    <Stack spacing={2}>
      {participation ? <TookPart module={module} participation={participation} /> : null}
      {survey.reviews ? (
        <Stack direction="row" useFlexGap sx={{ flexWrap: "wrap", gap: 1.5, alignItems: "center" }}>
          {groups.length ? <PillSelect label={t("activity_survey.group")} icon="group" value={group} onChange={setGroup} options={[{ value: "", label: t("activity_survey.group.all") }, ...groups.map(({ id, name }) => ({ value: id, label: name }))]} /> : null}
          <Typography variant="body2" color="text.secondary">
            {results ? t("activity_survey.responses.n", { n: results.responses }) : ""}
          </Typography>
          <Box sx={{ flex: 1 }} />
          <Button variant="outlined" icon="download" href={`/api/v1${path}/export${group ? `?group=${group}` : ""}`} disabled={!results || results.shown !== "shown" || results.responses === 0}>
            {t("activity_survey.export")}
          </Button>
        </Stack>
      ) : null}
      {failure ? <Failure error={failure as Error} onRetry={again} /> : null}
      {results?.shown === "too_few" ? <Alert severity="info">{t(survey.reviews ? "activity_survey.few.anonymous" : "activity_survey.few")}</Alert> : null}
      {results?.shown === "shown" && results.waiting ? <Alert severity="info">{t("activity_survey.waiting", { n: results.waiting })}</Alert> : null}
      {results?.shown === "after_answering" ? <Alert severity="info">{t("activity_survey.after")}</Alert> : null}
      {results?.shown === "shown" && results.responses === 0 ? <EmptyState icon="bar_chart" message={t("activity_survey.none")} /> : null}
      <Stack spacing={2} aria-busy={reading}>
        {results?.responses
          ? results.questions.map((found) => {
              const of = question(found.question);
              return of && asks(of) ? <OfQuestion key={found.question} module={module} question={of} found={found} group={group} reviews={survey.reviews} /> : null;
            })
          : null}
      </Stack>
    </Stack>
  );
}

/** How many people answered, and the reminder for the rest. */
function TookPart({ module, participation }: { readonly module: string; readonly participation: Participation }) {
  const { t, date, number } = useI18n();
  const { expected, answered, reminded_at, may_remind } = participation;
  const [asking, setAsking] = useState(false);
  const { busy, run } = useAction({ refresh: true, words: { "activity_survey.reminded_already": t("activity_survey.failed.reminded"), "activity_survey.closed": t("activity_survey.closed") } });
  const remind = async () => {
    await run(() => browserApi(`/activity_survey/surveys/${module}/reminders`, { method: "POST" }), { done: t("activity_survey.reminded") });
    setAsking(false);
  };
  const left = Math.max(0, expected - answered);
  return (
    <SectionCard
      dense
      title={t("activity_survey.took", { n: expected, done: number(answered), total: number(expected) })}
      actions={
        <Button variant="tonal" icon="notifications" disabled={!may_remind} onClick={() => setAsking(true)}>
          {t("activity_survey.remind")}
        </Button>
      }
    >
      <Stack spacing={1}>
        <Tally value={answered} total={expected} label={t("activity_survey.took.label")} text={t("activity_survey.share", { n: number(answered), share: number(expected ? Math.round((answered / expected) * 100) : 0) })} />
        {reminded_at ? (
          <Typography variant="body2" color="text.secondary" suppressHydrationWarning>
            {t("activity_survey.reminded.when", { when: date(reminded_at) })}
          </Typography>
        ) : null}
      </Stack>
      <ConfirmDialog open={asking} title={t("activity_survey.remind.title", { n: left })} confirmLabel={t("activity_survey.remind")} cancelLabel={t("activity_survey.cancel")} busy={busy} onConfirm={() => void remind()} onClose={() => setAsking(false)}>
        {t("activity_survey.remind.lead")}
      </ConfirmDialog>
    </SectionCard>
  );
}

/** What a question adds up to. */
function OfQuestion({ module, question, found, group, reviews }: { readonly module: string; readonly question: Question; readonly found: QuestionResults; readonly group: string; readonly reviews: boolean }) {
  const { t, number } = useI18n();
  const bar = (key: string, label: string, value: number) => (
    <Box component="li" key={key} sx={{ display: "grid", gap: 0.25 }}>
      <Typography variant="body2" sx={{ overflowWrap: "anywhere" }}>
        {label}
      </Typography>
      <Tally value={value} total={found.answers} label={label} text={t("activity_survey.share", { n: number(value), share: number(found.answers ? Math.round((value / found.answers) * 100) : 0) })} />
    </Box>
  );
  const bars = question.options?.length
    ? question.options.map((option) => bar(option.id, option.text, found.options.find((one) => one.option === option.id)?.answers ?? 0))
    : found.ranges.map(({ from, to, answers }) => {
        const [min, max] = [number(Number(from)), number(Number(to))];
        return bar(String(from), from === to ? min : t("activity_survey.between", { min, max }), answers);
      });
  const stats = (["mean", "median", "least", "most"] as const).flatMap((key) => {
    const value = found[key];
    return value == null ? [] : [{ key, value: number(Number(value)) }];
  });
  return (
    <SectionCard dense title={question.text} lead={t(question.several ? "activity_survey.answers.several" : "activity_survey.answers.n", { n: found.answers })}>
      <Stack spacing={2}>
        {stats.length ? (
          <Stack component="dl" direction="row" useFlexGap sx={{ flexWrap: "wrap", columnGap: 4, rowGap: 1, m: 0 }}>
            {stats.map(({ key, value }) => (
              <div key={key}>
                <Typography component="dt" variant="caption" color="text.secondary">
                  {t(`activity_survey.stat.${key}`)}
                </Typography>
                <Typography component="dd" variant="h4" sx={{ m: 0 }}>
                  {value}
                </Typography>
              </div>
            ))}
          </Stack>
        ) : null}
        {bars.length ? (
          <Stack component="ul" spacing={1.5} sx={{ listStyle: "none", m: 0, p: 0 }}>
            {bars}
          </Stack>
        ) : null}
        {question.kind === "text" && reviews ? <Texts key={group} module={module} question={question} group={group} disabled={found.answers === 0} /> : null}
      </Stack>
    </SectionCard>
  );
}
