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
 * A course of the campus as its administration changes it: its names, code, summary, language and dates, whether it is
 * shown, saved from the floating bar; its state changed from the head, where it is also deleted, after a grace period in which it can be kept; and a way to
 * open it.
 */

import Stack from "@mui/material/Stack";
import Switch from "@mui/material/Switch";
import FormControlLabel from "@mui/material/FormControlLabel";
import { useMemo, useState } from "react";

import { Button, ChangesBar, ConfirmDialog, SectionCard, SelectField, StatusBadge, TextField } from "@kampus/ui";

import { browserApi, versioned } from "../../../api/browser";
import type { Course } from "../../../api/types";
import { useI18n } from "../../../i18n/I18nProvider";
import { dayInput, dayStart } from "../../../i18n/moments";
import { PageHeader } from "../../shell/PageHeader";
import { useAction } from "../../shell/useAction";
import { useDraft } from "../../shell/useDraft";
import { type Reference, ReferencesEditor } from "../ReferencesEditor";
import { FieldInput, type FieldOfRecord } from "./FieldInput";
import type { ScopeData } from "./scope-data";
import type { ScopeTab } from "./scope-tabs";
import { ScopePanel } from "./ScopePanel";
import { ScopeTabs } from "./ScopeTabs";
import { useLeaveGuard } from "../../shell/LeaveGuard";
import { nextStates, stateTone } from "./words";

/** The props of `CourseEditor`. */
export interface CourseEditorProps {
  readonly course: Course;
  /** The name of its category. */
  readonly category: string;
  readonly campus: string;
  /** The custom fields of courses with the values of this one. */
  readonly fields: readonly FieldValue[];
  /** The identifiers other systems give the course. */
  readonly references: readonly Reference[];
  readonly tab: ScopeTab;
  /** What the tab other than the details shows. */
  readonly data: ScopeData;
}

/** A custom field with its value for the course. */
export interface FieldValue {
  readonly field: { readonly code: string; readonly name: string; readonly type: string; readonly required: boolean; readonly max_length?: number | null; readonly choices: readonly { readonly code: string; readonly label: string }[] };
  readonly value: unknown;
}

/** `<CourseEditor campus={campus} course={course} category="Sciences" fields={fields} tab="details" data={data} />` */
export function CourseEditor({ campus, course, category, fields, references, tab, data }: CourseEditorProps) {
  const { t, languages, languageName, calendarDay } = useI18n();
  const { busy, run, problems, forget } = useAction({ refresh: true, otherwise: t("admin.courses.failed") });
  const start = useMemo(
    () => ({
      full_name: course.full_name,
      short_name: course.short_name,
      code: course.code ?? "",
      summary: course.summary ?? "",
      language_code: course.language_code ?? "",
      starts_at: dayInput(course.starts_at),
      ends_at: dayInput(course.ends_at),
      shown: course.visibility.mode !== "hidden",
      fields: Object.fromEntries(fields.map((f) => [f.field.code, f.value ?? null])) as Record<string, unknown>,
    }),
    [course, fields],
  );
  const { draft: values, change: setValues, dirty, discard, settle } = useDraft(start);
  const guard = useLeaveGuard(dirty);
  const set = <K extends keyof typeof start>(field: K, value: (typeof start)[K]) => {
    forget(field);
    setValues((current) => ({ ...current, [field]: value }));
  };
  const text = (v: string) => (v.trim() === "" ? null : v.trim());

  const save = () =>
    run(
      async () => {
        const { fields: own, ...base } = values;
        const { fields: ownBefore, ...before } = start;
        for (const [code, value] of Object.entries(own)) {
          if (JSON.stringify(value) !== JSON.stringify(ownBefore[code])) await browserApi(`/courses/courses/${course.id}/fields/${encodeURIComponent(code)}`, { method: "PUT", body: { value } });
        }
        if (JSON.stringify(base) !== JSON.stringify(before)) {
          await browserApi(`/courses/courses/${course.id}`, {
            method: "PUT",
            headers: versioned(course.version),
            body: {
              full_name: values.full_name.trim(),
              short_name: values.short_name.trim(),
              code: text(values.code),
              summary: text(values.summary),
              layout: course.layout,
              language_code: text(values.language_code),
              starts_at: dayStart(values.starts_at),
              ends_at: dayStart(values.ends_at),
              visibility: values.shown ? { mode: "shown" } : { mode: "hidden" },
            },
          });
        }
        settle(values);
      },
      { done: t("admin.courses.saved") },
    );

  const [deleting, setDeleting] = useState(false);
  const move = (to: string) =>
    run(
      async () => {
        await browserApi(`/courses/courses/${course.id}/state`, { method: "PUT", headers: versioned(course.version), body: { to } });
        setDeleting(false);
      },
      { done: t(`admin.courses.state.done.${to}`) },
    );

  return (
    <Stack spacing={3}>
      <PageHeader
        title={course.full_name}
        lead={t("admin.courses.in", { name: category })}
        back={{ href: `/admin/courses?category=${course.category}`, label: t("admin.page.courses") }}
        meta={<StatusBadge label={course.deletion_due_at ? t("admin.courses.state.deletion.on", { date: calendarDay(course.deletion_due_at) }) : t(`admin.courses.state.${course.state}`)} tone={stateTone(course.state)} />}
        actions={
          <Stack direction="row" spacing={1} sx={{ flexWrap: "wrap" }}>
            <Button variant="outlined" icon="open_in_new" href={`/courses/${course.id}`}>
              {t("admin.courses.open.course")}
            </Button>
            {nextStates(course.state).map((to) => (
              <Button key={to} variant={to === "deletion_scheduled" ? "outlined" : "tonal"} tone={to === "deletion_scheduled" ? "danger" : "primary"} busy={busy} onClick={() => (to === "deletion_scheduled" ? setDeleting(true) : void move(to))}>
                {course.state === "deletion_scheduled" ? t("admin.courses.keep") : t(`admin.courses.state.to.${to}`)}
              </Button>
            ))}
          </Stack>
        }
      />
      <ScopeTabs base={`/admin/courses/${course.id}`} tab={tab} label={course.full_name} />
      {tab !== "details" ? (
        <ScopePanel campus={campus} scope={course.scope} kind="course" name={course.full_name} tab={tab} data={data} />
      ) : (
        <>
          <SectionCard title={t("admin.courses.section.identity")}>
            <Stack spacing={2.5}>
              <TextField label={t("admin.courses.field.full_name")} width="long" required value={values.full_name} error={problems["full_name"]} onChange={(event) => set("full_name", event.target.value)} />
              <Stack direction={{ xs: "column", sm: "row" }} spacing={2}>
                <TextField label={t("admin.courses.field.short_name")} width="medium" required value={values.short_name} error={problems["short_name"]} onChange={(event) => set("short_name", event.target.value)} />
                <TextField label={t("admin.courses.field.code")} width="short" value={values.code} error={problems["code"]} onChange={(event) => set("code", event.target.value)} />
              </Stack>
              <TextField label={t("admin.courses.field.summary")} multiline minRows={3} value={values.summary} error={problems["summary"]} onChange={(event) => set("summary", event.target.value)} />
            </Stack>
          </SectionCard>
          <SectionCard title={t("admin.courses.section.when")}>
            <Stack spacing={2.5}>
              <Stack direction={{ xs: "column", sm: "row" }} spacing={2}>
                <TextField label={t("admin.courses.field.starts_at")} type="date" width="short" value={values.starts_at} error={problems["starts_at"]} onChange={(event) => set("starts_at", event.target.value)} />
                <TextField label={t("admin.courses.field.ends_at")} type="date" width="short" value={values.ends_at} error={problems["ends_at"]} onChange={(event) => set("ends_at", event.target.value)} />
              </Stack>
              <SelectField
                label={t("admin.courses.field.language")}
                width="medium"
                value={values.language_code}
                onChange={(value) => set("language_code", value)}
                options={[{ value: "", label: t("admin.courses.field.language.any") }, ...languages.map((l) => ({ value: l, label: languageName(l) }))]}
              />
              <FormControlLabel control={<Switch checked={values.shown} onChange={(event) => set("shown", event.target.checked)} />} label={t("admin.courses.field.shown")} />
            </Stack>
          </SectionCard>
          {fields.length ? (
            <SectionCard title={t("admin.courses.section.fields")} lead={t("admin.courses.section.fields.lead")}>
              <Stack spacing={2.5}>
                {fields.map(({ field }) => (
                  <FieldInput key={field.code} campus={campus} field={field as FieldOfRecord} value={values.fields[field.code]} onChange={(value) => set("fields", { ...values.fields, [field.code]: value })} />
                ))}
              </Stack>
            </SectionCard>
          ) : null}
          <ReferencesEditor path={`/courses/courses/${course.id}/references`} references={references} />
        </>
      )}
      <ChangesBar open={dirty} label={course.full_name} message={t("changes.unsaved")} saveLabel={t("admin.courses.save")} discardLabel={t("changes.discard")} busy={busy} onSave={() => void save()} onDiscard={discard} />
      <ConfirmDialog
        open={deleting}
        title={t("admin.courses.delete.title", { name: course.full_name })}
        confirmLabel={t("admin.courses.state.to.deletion_scheduled")}
        cancelLabel={t("action.cancel")}
        busy={busy}
        onConfirm={() => void move("deletion_scheduled")}
        onClose={() => setDeleting(false)}
      >
        {t("admin.courses.delete.lead")}
      </ConfirmDialog>
      {guard}
    </Stack>
  );
}
