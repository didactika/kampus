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

import Dialog from "@mui/material/Dialog";
import DialogActions from "@mui/material/DialogActions";
import DialogContent from "@mui/material/DialogContent";
import DialogTitle from "@mui/material/DialogTitle";
import FormControlLabel from "@mui/material/FormControlLabel";
import IconButton from "@mui/material/IconButton";
import Stack from "@mui/material/Stack";
import Switch from "@mui/material/Switch";
import Tooltip from "@mui/material/Tooltip";
import Typography from "@mui/material/Typography";
import { useRouter } from "next/navigation";
import { useMemo, useState } from "react";

import { Button, ChangesBar, Icon, MultiSelectField, RowList, Row, SectionCard, SelectField, type SelectOption, TextField, useToast } from "@kampus/ui";

import { browserApi } from "../../../api/browser";
import { ApiError } from "../../../api/problem";
import { useI18n } from "../../../i18n/I18nProvider";
import { describe, KIND_ICONS } from "./criteria";
import { CRITERION_KINDS, type CriteriaView, type CriterionBody, type CriterionKind, type ModuleView, type Names, type PrerequisitesView } from "./types";

/** The props of `CriteriaEditor`. */
export interface CriteriaEditorProps {
  readonly course: string;
  readonly criteria: CriteriaView;
  readonly prerequisites: PrerequisitesView;
  readonly modules: readonly ModuleView[];
  readonly records: readonly { readonly id: string; readonly title: string }[];
  readonly roles: readonly { readonly id: string; readonly name: string }[];
  /** The other courses of the campus, each with its category. */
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
export function CriteriaEditor({ course, criteria, prerequisites, modules, records, roles, courses, names, editable }: CriteriaEditorProps) {
  const { t, calendarDay, number } = useI18n();
  const router = useRouter();
  const toast = useToast();
  // What was last saved, so the bar of changes compares with it and not with a page that is still being read again.
  const [base, setBase] = useState<CriteriaView>(criteria);
  const [baseRequires, setBaseRequires] = useState<readonly string[]>(prerequisites.requires);
  const [draft, setDraft] = useState<CriteriaView>(criteria);
  const [requires, setRequires] = useState<readonly string[]>(prerequisites.requires);
  const [adding, setAdding] = useState<{ readonly kind: CriterionKind; readonly fields: Fields } | null>(null);
  const [busy, setBusy] = useState(false);
  const criteriaChanged = JSON.stringify(draft) !== JSON.stringify(base);
  const requiresChanged = [...requires].sort().join() !== [...baseRequires].sort().join();
  // A course required first that the reader does not see stays chosen, named as such, so no change drops it.
  const offered = useMemo<readonly SelectOption[]>(() => {
    const unseen = [...new Set([...baseRequires, ...requires])].filter((id) => !courses.some((c) => c.value === id));
    return [...courses, ...unseen.map((id) => ({ value: id, label: t("tracking.course.unseen") }))];
  }, [courses, baseRequires, requires, t]);
  const known: Names = { ...names, courses: { ...names.courses, ...Object.fromEntries(offered.map((c) => [c.value, c.label])) } };
  const telling = { t, calendarDay, number };
  const list = draft.criteria;
  const added = adding ? criterionOf(adding.kind, adding.fields) : null;

  function move(index: number, by: number) {
    const next = [...list];
    const [taken] = next.splice(index, 1);
    if (!taken) return;
    next.splice(index + by, 0, taken);
    setDraft({ ...draft, criteria: next });
  }

  async function save() {
    setBusy(true);
    let saved = false;
    let step: "criteria" | "prerequisites" = "criteria";
    try {
      if (criteriaChanged) {
        const stored = await browserApi<CriteriaView>(`/progress/courses/${course}/criteria`, { method: "PUT", body: draft });
        setBase(stored);
        setDraft(stored);
        saved = true;
      }
      if (requiresChanged) {
        step = "prerequisites";
        const stored = await browserApi<PrerequisitesView>(`/progress/courses/${course}/prerequisites`, { method: "PUT", body: { requires } });
        setBaseRequires(stored.requires);
        setRequires(stored.requires);
        saved = true;
      }
      toast(t("tracking.criteria.saved"), "success");
    } catch (error) {
      const invalid = step === "prerequisites" ? t("tracking.prerequisites.invalid") : t("tracking.criteria.invalid");
      const why = error instanceof ApiError && error.code.includes("cycle") ? t("tracking.criteria.cycle") : error instanceof ApiError && error.status === 422 ? invalid : error instanceof ApiError && error.status === 403 ? t("tracking.denied") : t("error.generic");
      toast(saved ? `${t("tracking.criteria.saved.partly")} ${why}` : why, "danger");
    } finally {
      setBusy(false);
      if (saved) router.refresh();
    }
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
                      <Tooltip title={t("tracking.criteria.up")}>
                        <span>
                          <IconButton size="small" aria-label={t("tracking.criteria.up")} disabled={index === 0} onClick={() => move(index, -1)}>
                            <Icon name="arrow_upward" size="small" />
                          </IconButton>
                        </span>
                      </Tooltip>
                      <Tooltip title={t("tracking.criteria.down")}>
                        <span>
                          <IconButton size="small" aria-label={t("tracking.criteria.down")} disabled={index === list.length - 1} onClick={() => move(index, 1)}>
                            <Icon name="arrow_downward" size="small" />
                          </IconButton>
                        </span>
                      </Tooltip>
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
          <MultiSelectField label={t("tracking.prerequisites.requires")} width="long" disabled={!editable} options={offered} value={requires} onChange={setRequires} placeholder={t("tracking.prerequisites.search")} noMatch={t("tracking.prerequisites.none.found")} />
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
          setDraft(base);
          setRequires(baseRequires);
        }}
      />
      <Dialog open={adding !== null} onClose={() => setAdding(null)} fullWidth maxWidth="xs">
        <DialogTitle>{t("tracking.criteria.add")}</DialogTitle>
        <DialogContent>
          {adding ? (
            <Stack spacing={2} sx={{ pt: 1 }}>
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
              {adding.kind === "course" ? <SelectField label={t("tracking.field.course")} value={field("course")} onChange={(value) => set("course", value)} options={[{ value: "", label: t("tracking.field.choose") }, ...courses]} searchPlaceholder={t("tracking.prerequisites.search")} noMatch={t("tracking.prerequisites.none.found")} /> : null}
            </Stack>
          ) : null}
        </DialogContent>
        <DialogActions>
          <Button variant="text" onClick={() => setAdding(null)}>
            {t("changes.discard")}
          </Button>
          <Button
            variant="filled"
            icon="add"
            disabled={added === null}
            onClick={() => {
              if (!added) return;
              setDraft({ ...draft, criteria: [...list, added] });
              setAdding(null);
            }}
          >
            {t("tracking.criteria.add.one")}
          </Button>
        </DialogActions>
      </Dialog>
    </Stack>
  );
}
