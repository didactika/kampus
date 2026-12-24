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

/**
 * The tasks done behind the campus, newest first: what each does, how it goes and how many times it was tried, kept by
 * type and by state in the address. One that failed is done again, one that has not finished is cancelled, and each
 * tells every time it was tried.
 */

import Stack from "@mui/material/Stack";
import { useRouter } from "next/navigation";
import { useState, useTransition } from "react";

import { Button, ConfirmDialog, PillSelect, Row, RowList, SectionCard, SelectField, StatusBadge } from "@kampus/ui";

import { browserApi } from "../../../api/browser";
import type { Job, JobPage, JobType } from "../../../api/types";
import { useI18n } from "../../../i18n/I18nProvider";
import { useAddress } from "../../lists/useAddress";
import { usePagedRead } from "../../lists/usePagedRead";
import { EmptyState } from "../../shell/EmptyState";
import { Failure } from "../../shell/Failure";
import { useAction } from "../../shell/useAction";
import { TaskDialog } from "./TaskDialog";
import { EVERY_TASK, tasksAddress, type TasksAsked } from "./tasks";
import { Technical } from "./Technical";
import { byModule, JOB_STATES, JOB_TONES, jobName } from "./words";

/** The props of `TasksDesk`. */
export interface TasksDeskProps {
  readonly types: readonly JobType[];
  /** The first page, and where the server read it. */
  readonly address: string;
  readonly first: JobPage;
}

/** `<TasksDesk types={types} address={address} first={page} />` */
export function TasksDesk({ types, address, first }: TasksDeskProps) {
  const { t, language, relative } = useI18n();
  const router = useRouter();
  const [refreshing, refresh] = useTransition();
  const [asked, change] = useAddress<keyof TasksAsked>(EVERY_TASK);
  const { page, reading, failure, again, pager } = usePagedRead<JobPage>(tasksAddress(asked), { address, page: first });
  const { busy, run } = useAction({ words: { "tasks.job_not_failed": t("admin.tasks.changed"), "tasks.job_finished": t("admin.tasks.changed") } });
  const [opened, setOpened] = useState<Job | null>(null);
  const [cancelling, setCancelling] = useState<Job | null>(null);
  const summaries = new Map(types.map((type) => [type.code, type.summary]));
  const name = (job: Job) => jobName(t, job.type_code, summaries.get(job.type_code));
  const filtered = Boolean(asked.type || asked.state);

  const act = (job: Job, what: "retry" | "cancel", done: string) =>
    run(() => browserApi(`/tasks/jobs/${job.id}/${what}`, { method: "POST" }), { done }).then(() => {
      // Refused, it is no longer as it shows either.
      setCancelling(null);
      router.refresh();
    });

  return (
    <SectionCard
      icon="sync"
      title={t("admin.tasks.title")}
      lead={t("admin.tasks.lead")}
      actions={
        <Button variant="outlined" icon="refresh" busy={refreshing} onClick={() => refresh(() => router.refresh())}>
          {t("admin.tasks.refresh")}
        </Button>
      }
    >
      <Stack spacing={2}>
        <Stack direction={{ xs: "column", sm: "row" }} spacing={2} useFlexGap sx={{ flexWrap: "wrap", alignItems: { sm: "flex-end" } }}>
          <SelectField
            label={t("admin.tasks.type")}
            width="long"
            value={asked.type}
            onChange={(type) => change({ type })}
            options={[{ value: "", label: t("admin.tasks.type.any") }, ...byModule(t, language, types, (type) => jobName(t, type.code, type.summary))]}
            searchPlaceholder={t("admin.tasks.type.search")}
            noMatch={t("admin.tasks.type.none")}
          />
          <PillSelect
            label={t("admin.tasks.state")}
            icon="filter_list"
            value={asked.state}
            onChange={(state) => change({ state })}
            options={[{ value: "", label: t("admin.tasks.state.any") }, ...JOB_STATES.map((state) => ({ value: state, label: t(`admin.tasks.state.${state}`) }))]}
          />
        </Stack>
        {failure ? <Failure error={failure as Error} onRetry={again} /> : null}
        <div aria-busy={reading}>
          {page.items.length ? (
            <RowList label={t("admin.tasks.title")}>
              {page.items.map((job) => (
                <Row
                  key={job.id}
                  title={name(job)}
                  meta={
                    <Stack spacing={0.5}>
                      <Stack direction="row" spacing={1} useFlexGap sx={{ alignItems: "center", flexWrap: "wrap", rowGap: 0.5 }}>
                        <StatusBadge label={t(`admin.tasks.state.${job.state}`)} tone={JOB_TONES[job.state]} />
                        <span suppressHydrationWarning>{job.finished_at ? t("admin.tasks.finished", { when: relative(job.finished_at) }) : t("admin.tasks.asked", { when: relative(job.created_at) })}</span>
                        {job.state === "running" && job.progress > 0 ? <span>{t("admin.tasks.progress", { n: job.progress })}</span> : null}
                        {job.attempts > 1 ? <span>{t("admin.tasks.attempts", { n: job.attempts, most: job.max_attempts })}</span> : null}
                        {job.cancel_requested && job.state === "running" ? <span>{t("admin.tasks.cancelling")}</span> : null}
                      </Stack>
                      {job.last_error && job.state !== "succeeded" ? <Technical label={t("admin.system.detail")} text={job.last_error} /> : null}
                    </Stack>
                  }
                  actions={
                    <Stack direction="row" spacing={1} useFlexGap sx={{ flexWrap: "wrap" }}>
                      {job.state === "failed" ? (
                        <Button variant="outlined" size="small" busy={busy} aria-label={t("admin.tasks.retry.of", { name: name(job) })} onClick={() => void act(job, "retry", t("admin.tasks.retried"))}>
                          {t("admin.tasks.retry")}
                        </Button>
                      ) : null}
                      {job.state === "queued" || (job.state === "running" && !job.cancel_requested) ? (
                        <Button variant="text" size="small" aria-label={t("admin.tasks.cancel.of", { name: name(job) })} onClick={() => setCancelling(job)}>
                          {t("admin.tasks.cancel")}
                        </Button>
                      ) : null}
                      <Button variant="text" size="small" aria-label={t("admin.tasks.open.of", { name: name(job) })} onClick={() => setOpened(job)}>
                        {t("admin.tasks.open")}
                      </Button>
                    </Stack>
                  }
                />
              ))}
            </RowList>
          ) : (
            <EmptyState icon="sync" message={t(filtered ? "admin.tasks.none.asked" : "admin.tasks.none")} />
          )}
        </div>
        {pager}
      </Stack>
      <TaskDialog job={opened} name={opened ? name(opened) : ""} onClose={() => setOpened(null)} />
      <ConfirmDialog
        open={cancelling !== null}
        title={t("admin.tasks.cancel.title")}
        confirmLabel={t("admin.tasks.cancel.confirm")}
        cancelLabel={t("admin.tasks.cancel.keep")}
        busy={busy}
        onClose={() => setCancelling(null)}
        onConfirm={() => cancelling && void act(cancelling, "cancel", t("admin.tasks.cancelled"))}
      >
        {cancelling ? t(cancelling.state === "running" ? "admin.tasks.cancel.running" : "admin.tasks.cancel.queued", { name: name(cancelling) }) : null}
      </ConfirmDialog>
    </SectionCard>
  );
}
