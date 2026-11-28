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
 * How a course grades: its categories, each with how it aggregates, and its grade records, each with its range, the
 * grade to pass and its weight; a record or a category is added, changed or deleted, and a total may follow a formula
 * over other records.
 */

import Dialog from "@mui/material/Dialog";
import DialogActions from "@mui/material/DialogActions";
import DialogContent from "@mui/material/DialogContent";
import DialogTitle from "@mui/material/DialogTitle";
import FormControlLabel from "@mui/material/FormControlLabel";
import Stack from "@mui/material/Stack";
import Switch from "@mui/material/Switch";
import Typography from "@mui/material/Typography";
import { useRouter } from "next/navigation";
import { useState } from "react";

import { Button, ConfirmDialog, RowList, Row, SectionCard, SelectField, StatusBadge, TextField, useToast } from "@kampus/ui";

import { browserApi } from "../../../api/browser";
import { ApiError } from "../../../api/problem";
import { useI18n } from "../../../i18n/I18nProvider";
import { type CategoryView, METHODS, type RecordView } from "./types";

/** What the dialog edits. */
type Editing = { readonly kind: "record"; readonly record: RecordView | null } | { readonly kind: "category"; readonly category: CategoryView | null } | { readonly kind: "formula"; readonly record: RecordView };

/** `<GradebookSetup course={id} records={ordered} categories={categories} />` */
export function GradebookSetup({ course, records, categories }: { readonly course: string; readonly records: readonly RecordView[]; readonly categories: readonly CategoryView[] }) {
  const { t, number } = useI18n();
  const router = useRouter();
  const toast = useToast();
  const [editing, setEditing] = useState<Editing | null>(null);
  const [draft, setDraft] = useState<Record<string, string | boolean>>({});
  const [removing, setRemoving] = useState<{ readonly kind: "record" | "category"; readonly id: string; readonly name: string; readonly version: number } | null>(null);
  const [busy, setBusy] = useState(false);
  const categoryName = (id: string | null) => categories.find((c) => c.id === id)?.name ?? t("grades.setup.top");
  const categoryOptions = [{ value: "", label: t("grades.setup.top") }, ...categories.map((c) => ({ value: c.id, label: c.name }))];

  async function act(run: () => Promise<unknown>, done: string) {
    setBusy(true);
    try {
      await run();
      toast(done, "success");
      setEditing(null);
      router.refresh();
    } catch (error) {
      toast(error instanceof ApiError && error.status === 422 ? t("grades.setup.invalid") : t("error.generic"), "danger");
    } finally {
      setBusy(false);
    }
  }

  const text = (key: string) => String(draft[key] ?? "");
  const decimal = (key: string) => (text(key).trim() === "" ? null : text(key).trim().replace(",", "."));

  function save() {
    if (!editing) return;
    if (editing.kind === "formula") {
      const expression = text("expression").trim();
      void act(() => browserApi(`/records/records/${editing.record.id}/formula`, expression ? { method: "PUT", body: { expression } } : { method: "DELETE" }), t("grades.setup.formula.saved"));
      return;
    }
    if (editing.kind === "category") {
      const body = { name: text("name").trim(), method: text("method") || "mean", parent: text("parent") || null, drop_lowest: text("drop") ? Number(text("drop")) : null, keep_highest: null, exclude_empty: Boolean(draft["empty"]) };
      void act(
        () => (editing.category ? browserApi(`/records/record-categories/${editing.category.id}`, { method: "PUT", headers: { "If-Match": `"${editing.category.version}"` }, body: { ...body, parent: undefined } }) : browserApi(`/records/courses/${course}/records/categories`, { method: "POST", body: { ...body, place: { at: "last" } } })),
        t("grades.setup.saved"),
      );
      return;
    }
    const body = { title: text("title").trim(), category: text("category") || null, grade_type: "value", min: decimal("min") ?? "0", max: decimal("max") ?? "100", pass_grade: decimal("pass"), extra_credit: Boolean(draft["extra"]), ...(decimal("weight") === null ? {} : { weight: decimal("weight") }) };
    void act(
      () => (editing.record ? browserApi(`/records/records/${editing.record.id}`, { method: "PUT", headers: { "If-Match": `"${editing.record.version}"` }, body: { ...body, category: undefined } }) : browserApi(`/records/courses/${course}/records/items`, { method: "POST", body })),
      t("grades.setup.saved"),
    );
  }

  return (
    <Stack spacing={2.5}>
      <Stack direction="row" spacing={1}>
        <Button
          variant="filled"
          icon="add"
          onClick={() => {
            setDraft({ min: "0", max: "100", category: "" });
            setEditing({ kind: "record", record: null });
          }}
        >
          {t("grades.setup.record.add")}
        </Button>
        <Button
          variant="outlined"
          icon="create_new_folder"
          onClick={() => {
            setDraft({ method: "mean", parent: "" });
            setEditing({ kind: "category", category: null });
          }}
        >
          {t("grades.setup.category.add")}
        </Button>
      </Stack>
      {categories.length ? (
        <SectionCard title={t("grades.setup.categories")}>
          <RowList label={t("grades.setup.categories")}>
            {categories.map((category) => (
              <Row
                key={category.id}
                icon="folder"
                title={category.name}
                meta={[t(`grades.method.${category.method}`), category.parent ? categoryName(category.parent) : null].filter(Boolean).join(" · ")}
                actions={
                  <Stack direction="row" spacing={0.5}>
                    <Button
                      variant="text"
                      size="small"
                      icon="edit"
                      onClick={() => {
                        setDraft({ name: category.name, method: category.method, parent: category.parent ?? "", drop: category.drop_lowest === null ? "" : String(category.drop_lowest), empty: category.exclude_empty });
                        setEditing({ kind: "category", category });
                      }}
                    >
                      {t("participants.edit")}
                    </Button>
                    <Button variant="text" size="small" tone="danger" icon="delete" onClick={() => setRemoving({ kind: "category", id: category.id, name: category.name, version: category.version })}>
                      {t("grades.setup.delete")}
                    </Button>
                  </Stack>
                }
              />
            ))}
          </RowList>
        </SectionCard>
      ) : null}
      <SectionCard title={t("grades.setup.records")} lead={t("grades.setup.records.lead")}>
        {records.length ? (
          <RowList label={t("grades.setup.records")}>
            {records.map((record) => {
              const total = record.kind.endsWith("total");
              return (
                <Row
                  key={record.id}
                  icon={total ? "functions" : record.kind === "activity" ? "assignment" : "edit_note"}
                  title={record.kind === "course_total" ? t("grades.course.total") : record.title}
                  meta={
                    <Stack direction="row" spacing={1} sx={{ alignItems: "center", flexWrap: "wrap" }}>
                      <span>{t(`grades.kind.${record.kind}`)}</span>
                      {total ? null : <span>{t("grades.setup.range", { min: number(record.min), max: number(record.max) })}</span>}
                      {record.pass_grade ? <span>{t("grades.setup.pass.is", { grade: number(record.pass_grade) })}</span> : null}
                      {record.category ? <span>{categoryName(record.category)}</span> : null}
                      {record.locked_at ? <StatusBadge label={t("grades.locked.badge")} tone="neutral" /> : null}
                    </Stack>
                  }
                  actions={
                    <Stack direction="row" spacing={0.5}>
                      {total ? (
                        <Button
                          variant="text"
                          size="small"
                          icon="calculate"
                          onClick={() => {
                            void browserApi<{ readonly expression: string }>(`/records/records/${record.id}/formula`)
                              .then((found) => setDraft({ expression: found.expression }))
                              .catch(() => setDraft({ expression: "" }));
                            setEditing({ kind: "formula", record });
                          }}
                        >
                          {t("grades.setup.formula")}
                        </Button>
                      ) : (
                        <>
                          <Button
                            variant="text"
                            size="small"
                            icon="edit"
                            onClick={() => {
                              setDraft({ title: record.title, category: record.category ?? "", min: record.min, max: record.max, pass: record.pass_grade ?? "", weight: record.weight ?? "", extra: record.extra_credit });
                              setEditing({ kind: "record", record });
                            }}
                          >
                            {t("participants.edit")}
                          </Button>
                          {record.kind === "manual" ? (
                            <Button variant="text" size="small" tone="danger" icon="delete" onClick={() => setRemoving({ kind: "record", id: record.id, name: record.title, version: record.version })}>
                              {t("grades.setup.delete")}
                            </Button>
                          ) : null}
                        </>
                      )}
                    </Stack>
                  }
                />
              );
            })}
          </RowList>
        ) : (
          <Typography color="text.secondary">{t("grades.setup.none")}</Typography>
        )}
      </SectionCard>
      <Dialog open={editing !== null} onClose={() => !busy && setEditing(null)} fullWidth maxWidth="sm">
        <DialogTitle>
          {editing?.kind === "formula" ? t("grades.setup.formula.of", { name: editing.record.kind === "course_total" ? t("grades.course.total") : editing.record.title }) : editing?.kind === "category" ? (editing.category ? t("grades.setup.category.edit") : t("grades.setup.category.add")) : editing?.record ? t("grades.setup.record.edit") : t("grades.setup.record.add")}
        </DialogTitle>
        <DialogContent>
          <Stack spacing={2} sx={{ pt: 1 }}>
            {editing?.kind === "formula" ? (
              <>
                <Typography variant="body2" color="text.secondary">
                  {t("grades.setup.formula.lead")}
                </Typography>
                <TextField label={t("grades.setup.formula.expression")} multiline minRows={2} value={text("expression")} onChange={(event) => setDraft({ ...draft, expression: event.target.value })} />
                <Stack direction="row" useFlexGap spacing={1} sx={{ flexWrap: "wrap" }}>
                  {records
                    .filter((r) => r.id !== editing.record.id)
                    .map((r) => (
                      <Button key={r.id} variant="outlined" size="small" onClick={() => setDraft({ ...draft, expression: `${text("expression")}[[${r.id}]]` })}>
                        {r.kind === "course_total" ? t("grades.course.total") : r.title}
                      </Button>
                    ))}
                </Stack>
              </>
            ) : editing?.kind === "category" ? (
              <>
                <TextField label={t("grades.setup.name")} required autoFocus width="long" value={text("name")} onChange={(event) => setDraft({ ...draft, name: event.target.value })} />
                <SelectField label={t("grades.setup.method")} width="medium" value={text("method") || "mean"} onChange={(method) => setDraft({ ...draft, method })} options={METHODS.map((m) => ({ value: m, label: t(`grades.method.${m}`) }))} />
                {editing.category ? null : <SelectField label={t("grades.setup.parent")} width="medium" value={text("parent")} onChange={(parent) => setDraft({ ...draft, parent })} options={categoryOptions} />}
                <TextField label={t("grades.setup.drop")} hint={t("grades.setup.drop.hint")} type="number" width="number" value={text("drop")} onChange={(event) => setDraft({ ...draft, drop: event.target.value })} />
                <FormControlLabel control={<Switch checked={Boolean(draft["empty"])} onChange={(event) => setDraft({ ...draft, empty: event.target.checked })} />} label={t("grades.setup.empty")} />
              </>
            ) : (
              <>
                <TextField label={t("grades.setup.title")} required autoFocus width="long" value={text("title")} onChange={(event) => setDraft({ ...draft, title: event.target.value })} />
                <SelectField label={t("grades.setup.category")} width="medium" value={text("category")} onChange={(category) => setDraft({ ...draft, category })} options={categoryOptions} />
                <Stack direction={{ xs: "column", sm: "row" }} spacing={1.5}>
                  <TextField label={t("grades.setup.min")} width="number" value={text("min")} onChange={(event) => setDraft({ ...draft, min: event.target.value })} inputProps={{ inputMode: "decimal" }} />
                  <TextField label={t("grades.setup.max")} width="number" value={text("max")} onChange={(event) => setDraft({ ...draft, max: event.target.value })} inputProps={{ inputMode: "decimal" }} />
                  <TextField label={t("grades.setup.pass")} width="number" value={text("pass")} onChange={(event) => setDraft({ ...draft, pass: event.target.value })} inputProps={{ inputMode: "decimal" }} />
                  <TextField label={t("grades.setup.weight")} width="number" value={text("weight")} onChange={(event) => setDraft({ ...draft, weight: event.target.value })} inputProps={{ inputMode: "decimal" }} />
                </Stack>
                <FormControlLabel control={<Switch checked={Boolean(draft["extra"])} onChange={(event) => setDraft({ ...draft, extra: event.target.checked })} />} label={t("grades.setup.extra")} />
              </>
            )}
          </Stack>
        </DialogContent>
        <DialogActions>
          <Button variant="text" disabled={busy} onClick={() => setEditing(null)}>
            {t("changes.discard")}
          </Button>
          <Button variant="filled" icon="check" busy={busy} disabled={editing?.kind === "record" ? !text("title").trim() : editing?.kind === "category" ? !text("name").trim() : false} onClick={save}>
            {t("participants.save")}
          </Button>
        </DialogActions>
      </Dialog>
      <ConfirmDialog
        open={removing !== null}
        title={t("grades.setup.delete.title", { name: removing?.name ?? "" })}
        confirmLabel={t("grades.setup.delete")}
        cancelLabel={t("changes.discard")}
        tone="danger"
        busy={busy}
        onConfirm={() => {
          const item = removing;
          setRemoving(null);
          if (item) void act(() => browserApi(item.kind === "record" ? `/records/records/${item.id}` : `/records/record-categories/${item.id}`, { method: "DELETE", headers: { "If-Match": `"${item.version}"` } }), t("grades.setup.deleted"));
        }}
        onClose={() => setRemoving(null)}
      >
        {removing?.kind === "category" ? t("grades.setup.delete.category.lead") : t("grades.setup.delete.record.lead")}
      </ConfirmDialog>
    </Stack>
  );
}
