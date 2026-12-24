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
// @package   web
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

"use client";

/** Every time a task was tried: when, how long it took, how it ended and what it said when it failed. */

import Dialog from "@mui/material/Dialog";
import DialogActions from "@mui/material/DialogActions";
import DialogContent from "@mui/material/DialogContent";
import DialogTitle from "@mui/material/DialogTitle";
import Stack from "@mui/material/Stack";
import Typography from "@mui/material/Typography";

import { Button, Loading, Row, RowList } from "@kampus/ui";

import type { Job, JobDetail } from "../../../api/types";
import { useI18n } from "../../../i18n/I18nProvider";
import { Failure } from "../../shell/Failure";
import { useRead } from "../../shell/useRead";
import { Technical } from "./Technical";

/** `<TaskDialog job={job} name="Send the notifications" onClose={close} />`: open while there is a task. */
export function TaskDialog({ job, name, onClose }: { readonly job: Job | null; readonly name: string; readonly onClose: () => void }) {
  const { t, or, date } = useI18n();
  const { data, failure, again } = useRead<JobDetail>(job ? `/tasks/jobs/${job.id}` : null);
  const seconds = (from: string, to: string) => Math.max(0, Math.round((new Date(to).getTime() - new Date(from).getTime()) / 1000));
  return (
    <Dialog open={job !== null} onClose={onClose} fullWidth maxWidth="sm" aria-labelledby="task-title">
      <DialogTitle id="task-title">{name}</DialogTitle>
      <DialogContent>
        {failure ? (
          <Failure error={failure as Error} onRetry={again} />
        ) : !data ? (
          <Loading label={t("loading")} />
        ) : (
          <Stack spacing={2}>
            <Typography variant="body2" color="text.secondary">
              {t("admin.tasks.asked.on", { date: date(data.created_at) })}
              {data.state === "queued" ? ` · ${t("admin.tasks.from", { date: date(data.available_at) })}` : null}
            </Typography>
            {data.runs.length ? (
              <RowList label={t("admin.tasks.runs")}>
                {data.runs.map((attempt, i) => (
                  <Row
                    key={attempt.started_at}
                    title={t("admin.tasks.run", { n: i + 1 })}
                    meta={
                      <Stack spacing={0.5}>
                        <span>
                          {date(attempt.started_at)}
                          {attempt.ended_at ? ` · ${t("admin.tasks.took", { n: seconds(attempt.started_at, attempt.ended_at) })}` : null}
                          {attempt.outcome ? ` · ${or(`admin.tasks.outcome.${attempt.outcome}`, attempt.outcome)}` : null}
                        </span>
                        {attempt.error ? <Technical label={t("admin.system.detail")} text={attempt.error} /> : null}
                      </Stack>
                    }
                  />
                ))}
              </RowList>
            ) : (
              <Typography>{t("admin.tasks.runs.none")}</Typography>
            )}
          </Stack>
        )}
      </DialogContent>
      <DialogActions>
        <Button variant="text" onClick={onClose}>
          {t("action.close")}
        </Button>
      </DialogActions>
    </Dialog>
  );
}
