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

/** Responses one after another: each opens to show what was answered, and is taken away by whoever may. */

import Accordion from "@mui/material/Accordion";
import AccordionDetails from "@mui/material/AccordionDetails";
import AccordionSummary from "@mui/material/AccordionSummary";
import Alert from "@mui/material/Alert";
import Box from "@mui/material/Box";
import Stack from "@mui/material/Stack";
import Typography from "@mui/material/Typography";
import { useState } from "react";

import { Button, ConfirmDialog, Icon, Loading } from "@kampus/ui";
import { browserApi, EmptyState, Failure, type Served, useAction, useI18n, usePagedRead } from "@kampus/web/host/client";

import { asks, type Response, type Responses, responsesAddress, type Survey } from "./survey";

/** Nothing read yet, for a list that opens in a dialog. */
export const UNREAD: Served<Responses> = { address: "", page: { items: [], next: null, total: 0, waiting: 0 } };

/** The props of `ResponseList`. */
export interface ResponseListProps {
  readonly module: string;
  readonly survey: Survey;
  /** The first page, or `UNREAD`. */
  readonly served: Served<Responses>;
  /** The person whose responses show, or nobody for everybody's. */
  readonly account?: string;
}

/** `<ResponseList module={id} survey={survey} served={{ address, page }} />` */
export function ResponseList({ module, survey, served, account }: ResponseListProps) {
  const { t, date } = useI18n();
  const { page, reading, failure, again, pager } = usePagedRead(responsesAddress(module, account), served);
  const [gone, setGone] = useState<Response | null>(null);
  const { busy, run } = useAction({ refresh: true });
  const remove = async () => {
    if (!gone) return;
    const done = await run(() => browserApi(`/activity_survey/surveys/${module}/responses/${gone.id}`, { method: "DELETE" }), { done: t("activity_survey.response.deleted") });
    setGone(null);
    if (done) again();
  };
  const told = (one: Response) => {
    const number = t("activity_survey.response.n", { n: one.number });
    return one.submitted_at ? t("activity_survey.response.when", { response: number, when: date(one.submitted_at) }) : number;
  };
  return (
    <Stack spacing={2} aria-busy={reading}>
      {failure ? <Failure error={failure as Error} onRetry={again} /> : null}
      {page === UNREAD.page && reading ? <Loading label={t("activity_survey.reading")} /> : null}
      {page.waiting ? <Alert severity="info">{t("activity_survey.waiting", { n: page.waiting })}</Alert> : null}
      {page.items.length === 0 && !reading && !failure ? <EmptyState icon="fact_check" message={t("activity_survey.none")} /> : null}
      <div>
        {page.items.map((one, index) => (
          <Accordion key={one.id} disableGutters defaultExpanded={index === 0} slotProps={{ transition: { unmountOnExit: true } }}>
            <AccordionSummary expandIcon={<Icon name="keyboard_arrow_down" />}>
              <Typography component="span" sx={{ fontWeight: 600 }} suppressHydrationWarning>
                {told(one)}
              </Typography>
            </AccordionSummary>
            <AccordionDetails>
              <Stack spacing={2}>
                <Answers survey={survey} response={one} />
                {survey.manages ? (
                  <Button variant="text" tone="danger" icon="delete" onClick={() => setGone(one)} sx={{ alignSelf: "flex-start" }}>
                    {t("activity_survey.response.delete")}
                  </Button>
                ) : null}
              </Stack>
            </AccordionDetails>
          </Accordion>
        ))}
      </div>
      {pager}
      <ConfirmDialog open={gone !== null} tone="danger" title={t("activity_survey.response.delete.title")} confirmLabel={t("activity_survey.response.delete")} cancelLabel={t("activity_survey.cancel")} busy={busy} onConfirm={() => void remove()} onClose={() => setGone(null)}>
        {t(survey.anonymous ? "activity_survey.response.delete.anonymous" : "activity_survey.response.delete.named")}
      </ConfirmDialog>
    </Stack>
  );
}

/** What was answered to each question. */
function Answers({ survey, response }: { readonly survey: Survey; readonly response: Response }) {
  const { t, number } = useI18n();
  return (
    <Stack component="dl" spacing={1.5} sx={{ m: 0 }}>
      {survey.questions.filter(asks).map((question) => {
        const answer = response.answers.find((one) => one.question === question.id);
        const chosen = (question.options ?? []).filter((option) => answer?.options?.includes(option.id)).map((option) => option.text);
        const said = answer?.number != null ? number(Number(answer.number)) : (answer?.text ?? chosen.join(", "));
        return (
          <Box key={question.id}>
            <Typography component="dt" variant="body2" color="text.secondary" sx={{ overflowWrap: "anywhere" }}>
              {question.text}
            </Typography>
            <Typography component="dd" sx={{ m: 0, whiteSpace: "pre-wrap", overflowWrap: "anywhere" }} color={said ? undefined : "text.secondary"}>
              {said || t("activity_survey.unanswered")}
            </Typography>
          </Box>
        );
      })}
    </Stack>
  );
}
