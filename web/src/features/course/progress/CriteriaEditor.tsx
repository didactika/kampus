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
 * What completes a course: its criteria, all of them or any, in order, added, moved and removed; whether a completion
 * stays once reached; and the courses a person completes first. The changes are kept together and saved at once;
 * whoever may not set them reads them only.
 */

import FormControlLabel from "@mui/material/FormControlLabel";
import IconButton from "@mui/material/IconButton";
import Stack from "@mui/material/Stack";
import Switch from "@mui/material/Switch";
import Tooltip from "@mui/material/Tooltip";
import Typography from "@mui/material/Typography";
import { useMemo, useState } from "react";

import { Button, ChangesBar, Icon, moved, MultiSelectField, OrderButtons, RowList, Row, SectionCard, SelectField, type SelectOption, TextField } from "@kampus/ui";

import { browserApi } from "../../../api/browser";
import { useI18n } from "../../../i18n/I18nProvider";
import { useCourseSearch } from "../../courses/useCourseSearch";
import { FormDialog } from "../../shell/FormDialog";
import { useLeaveGuard } from "../../shell/LeaveGuard";
import { useAction } from "../../shell/useAction";
import { useDraft } from "../../shell/useDraft";
import { describe, KIND_ICONS } from "./criteria";
import { CRITERION_KINDS, type CriteriaView, type CriterionBody, type CriterionKind, type ModuleView, type Names, type PrerequisitesView } from "./types";

/** The props of `CriteriaEditor`. */
export interface CriteriaEditorProps {
  readonly campus: string;
  readonly course: string;
  readonly criteria: CriteriaView;
  readonly prerequisites: PrerequisitesView;
  readonly modules: readonly ModuleView[];
  readonly records: readonly { readonly id: string; readonly title: string }[];
  readonly roles: readonly { readonly id: string; readonly name: string }[];
  /** The other courses already named, by what completes this one or by those it requires. */
  readonly courses: readonly SelectOption[];
  readonly names: Names;
  /** Whether the reader sets what completes the course, or only reads it. */
  readonly editable: boolean;
}

/** What the dialog of a new criterion holds, as written. */
type Fields = Record<string, string>;

/** The criterion the fields write, or null while one is missing. */
function criterionOf(kind: CriterionKind, fields: Fields): CriterionBody | null {
  const value = (key: string) => (fields[key] ?? "").trim();
  switch (kind) {
    case "activity":
      return value("module") ? { kind, module: value("module"), required: value("required") === "passed" ? "passed" : "done" } : null;
    case "grade": {
      const percent = Number(value("percent").replace(",", "."));
      return value("record") && value("percent") && percent >= 0 && percent <= 100 ? { kind, record: value("record"), min_percent: String(Number(percent.toFixed(4))) } : null;
    }
    case "date":
      return value("date") ? { kind, on_or_after: `${value("date")}T00:00:00Z` } : null;
    case "duration": {
      const days = Number(value("days"));
      return Number.isInteger(days) && days > 0 ? { kind, enrolled_days: days } : null;
    }
    case "role_approval":
      return value("role") ? { kind, role: value("role") } : null;
    case "course":
      return value("course") ? { kind, course: value("course") } : null;
  }
}

/** `<CriteriaEditor course={id} criteria={…} prerequisites={…} modules={…} records={…} roles={…} courses={…} names={…} />` */
export function CriteriaEditor({ campus, course, criteria, prerequisites, modules, records, roles, courses, names, editable }: CriteriaEditorProps) {
  const { t, calendarDay, number } = useI18n();
  const { busy, run } = useAction({ words: { "403": t("tracking.denied") } });
  const { draft, change: setDraft, dirty: criteriaChanged, discard: discardCriteria, settle: settleCriteria } = useDraft<CriteriaView>(criteria);
  const { draft: requires, change: setRequires, dirty: requiresChanged, discard: discardRequires, settle: settleRequires } = useDraft<readonly string[]>(prerequisites.requires);
  const [adding, setAdding] = useState<{ readonly kind: CriterionKind; readonly fields: Fields } | null>(null);
  const [found, setFound] = useState<readonly SelectOption[]>([]);
  const guard = useLeaveGuard(editable && (criteriaChanged || requiresChanged));
  // A course required first that the reader does not see stays chosen, named as such, so no change drops it.
  const offered = useMemo<readonly SelectOption[]>(() => {
    const named = [...courses, ...found];
    return [...named, ...requires.filter((id) => !named.some((c) => c.value === id)).map((id) => ({ value: id, label: t("tracking.course.unseen") }))];
  }, [courses, found, requires, t]);
  const chosenCourse = adding?.fields["course"];
  const search = useCourseSearch({ campus, chosen: useMemo(() => [...requires, ...(chosenCourse ? [chosenCourse] : [])], [requires, chosenCourse]), known: offered, except: course });
  /** Keeps the names of courses just chosen, whatever is searched next. */
  const remember = (ids: readonly string[]) => setFound((names) => [...names, ...search.options.filter((one) => ids.includes(one.value) && !offered.some((known) => known.value === one.value))]);
  const known: Names = { ...names, courses: { ...names.courses, ...Object.fromEntries(offered.map((c) => [c.value, c.label])) } };
  const telling = { t, calendarDay, number };
  const list = draft.criteria;
  const added = adding ? criterionOf(adding.kind, adding.fields) : null;

  /** The criteria and the courses required first are saved one after the other, and what could be saved stays saved. */
  async function save() {
    const cycle = t("tracking.criteria.cycle");
    const words = (invalid: string) => ({ "progress.criteria_cycle": cycle, "progress.prerequisites_cycle": cycle, "403": t("tracking.denied"), "422": invalid });
    const criteriaDone =
      !criteriaChanged ||
      (await run(
        async () => {
          await browserApi(`/progress/courses/${course}/criteria`, { method: "PUT", body: draft });
          settleCriteria(draft);
        },
        { done: requiresChanged ? undefined : t("tracking.criteria.saved"), words: words(t("tracking.criteria.invalid")), refresh: true },
      ));
    if (!criteriaDone || !requiresChanged) return;
    await run(
      async () => {
        await browserApi(`/progress/courses/${course}/prerequisites`, { method: "PUT", body: { requires } });
        settleRequires(requires);
      },
      { done: t("tracking.criteria.saved"), words: words(`${criteriaChanged ? `${t("tracking.criteria.saved.partly")} ` : ""}${t("tracking.prerequisites.invalid")}`), refresh: true },
    );
  }

  const field = (key: string) => adding?.fields[key] ?? "";
  const set = (key: string, value: string) => adding && setAdding({ ...adding, fields: { ...adding.fields, [key]: value } });

  return (
    <Stack spacing={2.5} sx={{ pb: 10 }}>
      <SectionCard
        icon="task_alt"
        title={t("tracking.criteria.title")}
        lead={t("tracking.criteria.lead")}
        actions={
          editable ? (
            <Button variant="outlined" icon="add" onClick={() => setAdding({ kind: "activity", fields: { required: "done" } })}>
              {t("tracking.criteria.add")}
            </Button>
          ) : null
        }
      >
        <Stack spacing={2}>
          <Stack direction={{ xs: "column", sm: "row" }} spacing={2} sx={{ alignItems: { sm: "center" } }}>
            <SelectField
              label={t("tracking.criteria.aggregation")}
              width="medium"
              disabled={!editable}
              value={draft.aggregation}
              onChange={(value) => setDraft({ ...draft, aggregation: value === "any" ? "any" : "all" })}
              options={[
                { value: "all", label: t("tracking.criteria.aggregation.all") },
                { value: "any", label: t("tracking.criteria.aggregation.any") },
              ]}
            />
            <FormControlLabel disabled={!editable} control={<Switch checked={draft.final} onChange={(event) => setDraft({ ...draft, final: event.target.checked })} />} label={t("tracking.criteria.final")} />
          </Stack>
          {list.length ? (
            <RowList label={t("tracking.criteria.title")}>
              {list.map((criterion, index) => (
                <Row
                  key={`${index}-${JSON.stringify(criterion)}`}
                  icon={KIND_ICONS[criterion.kind]}
                  title={describe(criterion, known, telling)}
                  meta={t(`tracking.kind.${criterion.kind}`)}
                  actions={
                    editable ? (
                      <Stack direction="row">
                        <OrderButtons index={index} count={list.length} onMove={(by) => setDraft({ ...draft, criteria: moved(list, index, by) })} labels={{ up: t("tracking.criteria.up"), down: t("tracking.criteria.down") }} />
                        <Tooltip title={t("tracking.criteria.remove")}>
                          <IconButton size="small" aria-label={t("tracking.criteria.remove")} onClick={() => setDraft({ ...draft, criteria: list.filter((_, i) => i !== index) })}>
                            <Icon name="delete" size="small" />
                          </IconButton>
                        </Tooltip>
                      </Stack>
                    ) : null
                  }
                />
              ))}
            </RowList>
          ) : (
            <Typography color="text.secondary">{t("tracking.criteria.empty")}</Typography>
          )}
        </Stack>
      </SectionCard>
      <SectionCard icon="school" title={t("tracking.prerequisites.title")} lead={t("tracking.prerequisites.lead")}>
        <Stack spacing={2}>
          <MultiSelectField label={t("tracking.prerequisites.requires")} width="long" disabled={!editable} {...search} value={requires} onChange={(ids) => (remember(ids), setRequires(ids))} placeholder={t("tracking.prerequisites.search")} noMatch={t("tracking.prerequisites.none.found")} />
          <Typography variant="body2" color="text.secondary">
            {prerequisites.required_by.length ? t("tracking.prerequisites.required_by", { names: prerequisites.required_by.map((id) => known.courses[id] ?? t("tracking.unknown")).join(", ") }) : t("tracking.prerequisites.required_by.none")}
          </Typography>
        </Stack>
      </SectionCard>
      <ChangesBar
        open={editable && (criteriaChanged || requiresChanged)}
        label={t("tracking.criteria.title")}
        message={t("changes.unsaved")}
        saveLabel={t("tracking.criteria.save")}
        discardLabel={t("changes.discard")}
        busy={busy}
        onSave={() => void save()}
        onDiscard={() => {
          discardCriteria();
          discardRequires();
        }}
      />
      {guard}
      <FormDialog
        open={adding !== null}
        title={t("tracking.criteria.add")}
        submit={t("tracking.criteria.add.one")}
        icon="add"
        maxWidth="xs"
        ready={added !== null}
        onSubmit={() => {
          if (!added) return;
          setDraft({ ...draft, criteria: [...list, added] });
          setAdding(null);
        }}
        onClose={() => setAdding(null)}
      >
        {adding ? (
          <>
            <SelectField label={t("tracking.criteria.kind")} value={adding.kind} onChange={(value) => setAdding({ kind: value as CriterionKind, fields: value === "activity" ? { required: "done" } : {} })} options={CRITERION_KINDS.map((kind) => ({ value: kind, label: t(`tracking.kind.${kind}`) }))} hint={t(`tracking.kind.${adding.kind}.hint`)} />
            {adding.kind === "activity" ? (
              <>
                <SelectField label={t("tracking.field.module")} value={field("module")} onChange={(value) => set("module", value)} options={[{ value: "", label: t("tracking.field.choose") }, ...modules.map((m) => ({ value: m.id, label: m.title, group: m.section }))]} />
                <SelectField
                  label={t("tracking.field.required")}
                  value={field("required") || "done"}
                  onChange={(value) => set("required", value)}
                  options={[
                    { value: "done", label: t("tracking.field.required.done") },
                    { value: "passed", label: t("tracking.field.required.passed") },
                  ]}
                />
              </>
            ) : null}
            {adding.kind === "grade" ? (
              <>
                <SelectField label={t("tracking.field.record")} value={field("record")} onChange={(value) => set("record", value)} options={[{ value: "", label: t("tracking.field.choose") }, ...records.map((r) => ({ value: r.id, label: r.title }))]} />
                <TextField label={t("tracking.field.percent")} width="number" inputProps={{ inputMode: "decimal" }} value={field("percent")} onChange={(event) => set("percent", event.target.value)} />
              </>
            ) : null}
            {adding.kind === "date" ? <TextField label={t("tracking.field.date")} type="date" width="medium" value={field("date")} onChange={(event) => set("date", event.target.value)} /> : null}
            {adding.kind === "duration" ? <TextField label={t("tracking.field.days")} width="number" inputProps={{ inputMode: "numeric" }} value={field("days")} onChange={(event) => set("days", event.target.value)} /> : null}
            {adding.kind === "role_approval" ? <SelectField label={t("tracking.field.role")} value={field("role")} onChange={(value) => set("role", value)} options={[{ value: "", label: t("tracking.field.choose") }, ...roles.map((r) => ({ value: r.id, label: r.name }))]} /> : null}
            {adding.kind === "course" ? <SelectField label={t("tracking.field.course")} value={field("course")} onChange={(value) => (remember([value]), set("course", value))} {...search} searchPlaceholder={t("tracking.prerequisites.search")} noMatch={t("tracking.prerequisites.none.found")} /> : null}
          </>
        ) : null}
      </FormDialog>
    </Stack>
  );
}
