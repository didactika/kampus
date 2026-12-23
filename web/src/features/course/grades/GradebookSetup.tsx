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

import FormControlLabel from "@mui/material/FormControlLabel";
import Stack from "@mui/material/Stack";
import Switch from "@mui/material/Switch";
import Typography from "@mui/material/Typography";
import { useState } from "react";

import { Button, ConfirmDialog, OrderButtons, RowList, Row, SectionCard, SelectField, StatusBadge, TextField } from "@kampus/ui";

import { browserApi, versioned } from "../../../api/browser";
import { ApiError } from "../../../api/problem";
import { useI18n } from "../../../i18n/I18nProvider";
import { FormDialog } from "../../shell/FormDialog";
import { useAction } from "../../shell/useAction";
import type { Scale } from "../../../api/types";
import { type CategoryView, METHODS, type RecordView } from "./types";

/** The types a grade written by hand may be of. */
const GRADE_TYPES = ["value", "scale", "text"] as const;

/** What the dialog edits. */
type Editing = { readonly kind: "record"; readonly record: RecordView | null } | { readonly kind: "category"; readonly category: CategoryView | null } | { readonly kind: "formula"; readonly record: RecordView };

/** The props of `GradebookSetup`. */
export interface GradebookSetupProps {
  readonly course: string;
  /** The records in the order of the tree. */
  readonly records: readonly RecordView[];
  readonly categories: readonly CategoryView[];
  /** The scales offered to new records. */
  readonly scales: readonly Scale[];
  /** The versions of the scales the records grade with, which may no longer be offered. */
  readonly used: readonly Scale[];
}

/** `<GradebookSetup course={id} records={ordered} categories={categories} scales={scales} used={used} />` */
export function GradebookSetup({ course, records, categories, scales, used }: GradebookSetupProps) {
  const { t, number } = useI18n();
  const { busy, run, problems, forget } = useAction({ refresh: true, words: { "422": t("grades.setup.invalid"), "records.record_graded": t("grades.setup.graded"), "records.locked": t("grades.setup.locked") } });
  const [editing, setEditing] = useState<Editing | null>(null);
  const [draft, setDraft] = useState<Record<string, string | boolean>>({});
  const [removing, setRemoving] = useState<{ readonly kind: "record" | "category"; readonly id: string; readonly name: string; readonly version: number } | null>(null);
  /** The category of the course itself, which holds the others and what is in none. */
  const root = categories.find((c) => !c.parent);
  const within = categories.filter((c) => c !== root);
  const categoryName = (id: string | null) => within.find((c) => c.id === id)?.name ?? t("grades.setup.top");
  const categoryOptions = [{ value: root?.id ?? "", label: t("grades.setup.top") }, ...within.map((c) => ({ value: c.id, label: c.name }))];
  /** The scales a record may take: those offered, and the one it already has when it is no longer among them. */
  const choices = (record: RecordView | null) => {
    const kept = record?.scale && !scales.some((scale) => scale.id === record.scale) ? used.filter((scale) => scale.id === record.scale) : [];
    return [...scales, ...kept].map((scale) => ({ value: scale.id, label: scale.name }));
  };
  /** The items of a version of a scale, offered or not. */
  const itemsOf = (scale: string) => [...scales, ...used].find((known) => known.id === scale)?.items ?? [];
  /** What a record grades with: its range, its scale or a text. */
  const typeText = (record: RecordView) => {
    if (record.grade_type === "value") return t("grades.setup.range", { min: number(record.min), max: number(record.max) });
    return (record.grade_type === "scale" && used.find((scale) => scale.id === record.scale)?.name) || t(`grades.type.${record.grade_type}`);
  };
  /** The records a record is ordered among: those of its category that are not totals. */
  const siblings = (record: RecordView) => records.filter((r) => r.category === record.category && !r.kind.endsWith("total"));

  /** Moves a record one place up or down in its category. */
  const move = (record: RecordView, by: -1 | 1) => {
    const list = siblings(record);
    const sibling = list[list.indexOf(record) + by];
    if (sibling) void run(() => browserApi(`/records/records/${record.id}/move`, { method: "POST", body: { category: record.category, place: { at: by < 0 ? "before" : "after", sibling: sibling.id } } }), { done: t("grades.setup.moved") });
  };

  /** Keeps what the form holds, and closes it. */
  const keep = (change: () => Promise<unknown>, done: string) =>
    run(
      async () => {
        await change();
        setEditing(null);
      },
      { done },
    );

  /** Opens the formula of a total once it is read: an empty form would take away one that could not be. */
  const openFormula = (record: RecordView) =>
    run(
      async () => {
        const found = await browserApi<{ readonly expression: string }>(`/records/records/${record.id}/formula`).catch((failure: unknown) => {
          if (failure instanceof ApiError && failure.status === 404) return { expression: "" };
          throw failure;
        });
        setDraft({ expression: found.expression });
        setEditing({ kind: "formula", record });
      },
      { refresh: false },
    );

  const text = (key: string) => String(draft[key] ?? "");
  /** Writes a field, and forgets what the course said was wrong with it. */
  const write = (key: string, name: string) => (event: { readonly target: { readonly value: string } }) => {
    forget(name);
    setDraft((now) => ({ ...now, [key]: event.target.value }));
  };
  const decimal = (key: string) => (text(key).trim() === "" ? null : text(key).trim().replace(",", "."));

  function save() {
    if (!editing) return;
    if (editing.kind === "formula") {
      const expression = text("expression").trim();
      void keep(() => browserApi(`/records/records/${editing.record.id}/formula`, expression ? { method: "PUT", body: { expression } } : { method: "DELETE" }), t("grades.setup.formula.saved"));
      return;
    }
    if (editing.kind === "category") {
      const body = { name: text("name").trim(), method: text("method") || "natural", parent: text("parent") || null, drop_lowest: Number(text("drop") || 0), keep_highest: Number(text("keep") || 0), exclude_empty: Boolean(draft["empty"]) };
      void keep(
        () => (editing.category ? browserApi(`/records/record-categories/${editing.category.id}`, { method: "PUT", headers: versioned(editing.category.version), body: { ...body, parent: undefined } }) : browserApi(`/records/courses/${course}/records/categories`, { method: "POST", body: { ...body, place: { at: "last" } } })),
        t("grades.setup.saved"),
      );
      return;
    }
    const { record } = editing;
    const type = text("type") || "value";
    const category = text("category") || null;
    const fields = {
      title: text("title").trim(),
      grade_type: type,
      scale: type === "scale" ? text("scale") : null,
      ...(type === "scale" ? {} : { min: decimal("min") ?? "0", max: decimal("max") ?? "100" }),
      pass_grade: type === "text" ? null : decimal("pass"),
      extra_credit: Boolean(draft["extra"]),
      weight: decimal("weight") ?? "1",
    };
    void keep(async () => {
      if (!record) return browserApi(`/records/courses/${course}/records/items`, { method: "POST", body: { ...fields, category } });
      // What the form does not show goes back as it was: the change replaces every field of the record.
      const kept = { multiplier: record.multiplier, offset: record.offset, hidden_until: record.hidden_until };
      await browserApi(`/records/records/${record.id}`, { method: "PUT", headers: versioned(record.version), body: { ...kept, ...fields } });
      if (category !== record.category) await browserApi(`/records/records/${record.id}/move`, { method: "POST", body: { category, place: { at: "last" } } });
      return undefined;
    }, t("grades.setup.saved"));
  }

  return (
    <Stack spacing={2.5}>
      <Stack direction="row" spacing={1} sx={{ flexWrap: "wrap" }}>
        <Button
          variant="filled"
          icon="add"
          onClick={() => {
            setDraft({ type: "value", min: "0", max: "100", category: root?.id ?? "" });
            setEditing({ kind: "record", record: null });
          }}
        >
          {t("grades.setup.record.add")}
        </Button>
        <Button
          variant="outlined"
          icon="create_new_folder"
          onClick={() => {
            setDraft({ method: "natural", parent: root?.id ?? "", empty: true });
            setEditing({ kind: "category", category: null });
          }}
        >
          {t("grades.setup.category.add")}
        </Button>
      </Stack>
      {within.length ? (
        <SectionCard title={t("grades.setup.categories")}>
          <RowList label={t("grades.setup.categories")}>
            {within.map((category) => (
              <Row
                key={category.id}
                icon="folder"
                title={category.name}
                meta={[t(`grades.method.${category.method}`), category.parent && category.parent !== root?.id ? categoryName(category.parent) : null].filter(Boolean).join(" · ")}
                actions={
                  <Stack direction="row" spacing={0.5}>
                    <Button
                      variant="text"
                      size="small"
                      icon="edit"
                      onClick={() => {
                        setDraft({ name: category.name, method: category.method, parent: category.parent ?? "", drop: String(category.drop_lowest || ""), keep: String(category.keep_highest || ""), empty: category.exclude_empty });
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
                      {total ? null : <span>{typeText(record)}</span>}
                      {record.pass_grade ? <span>{t("grades.setup.pass.is", { grade: itemsOf(record.scale ?? "")[Number(record.pass_grade) - 1] ?? number(record.pass_grade) })}</span> : null}
                      {record.category && record.category !== root?.id ? <span>{categoryName(record.category)}</span> : null}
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
                          disabled={busy}
                          onClick={() => void openFormula(record)}
                        >
                          {t("grades.setup.formula")}
                        </Button>
                      ) : (
                        <>
                          <OrderButtons index={siblings(record).indexOf(record)} count={siblings(record).length} disabled={busy} onMove={(by) => move(record, by)} labels={{ up: t("order.up"), down: t("order.down") }} names={{ up: t("order.up.of", { name: record.title }), down: t("order.down.of", { name: record.title }) }} />
                          <Button
                            variant="text"
                            size="small"
                            icon="edit"
                            disabled={Boolean(record.locked_at)}
                            onClick={() => {
                              setDraft({ title: record.title, type: record.grade_type, scale: record.scale ?? "", category: record.category ?? "", min: record.min, max: record.max, pass: record.pass_grade ?? "", weight: record.weight ?? "", extra: record.extra_credit });
                              setEditing({ kind: "record", record });
                            }}
                          >
                            {t("participants.edit")}
                          </Button>
                          <Button variant="text" size="small" icon={record.locked_at ? "lock_open" : "lock"} disabled={busy} onClick={() => void run(() => browserApi(`/records/records/${record.id}/lock`, { method: record.locked_at ? "DELETE" : "PUT" }), { done: t(record.locked_at ? "grades.setup.unlock.done" : "grades.setup.lock.done") })}>
                            {t(record.locked_at ? "grades.unlock" : "grades.lock")}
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
      <FormDialog
        open={editing !== null}
        title={editing?.kind === "formula" ? t("grades.setup.formula.of", { name: editing.record.kind === "course_total" ? t("grades.course.total") : editing.record.title }) : editing?.kind === "category" ? (editing.category ? t("grades.setup.category.edit") : t("grades.setup.category.add")) : editing?.record ? t("grades.setup.record.edit") : t("grades.setup.record.add")}
        submit={t("participants.save")}
        busy={busy}
        ready={editing?.kind === "record" ? Boolean(text("title").trim()) && (text("type") !== "scale" || Boolean(text("scale"))) : editing?.kind === "category" ? Boolean(text("name").trim()) : true}
        onSubmit={save}
        onClose={() => setEditing(null)}
      >
        {editing?.kind === "formula" ? (
          <>
            <Typography variant="body2" color="text.secondary">
              {t("grades.setup.formula.lead")}
            </Typography>
            <TextField label={t("grades.setup.formula.expression")} multiline minRows={2} value={text("expression")} error={problems["expression"]} onChange={write("expression", "expression")} />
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
            <TextField label={t("grades.setup.name")} required autoFocus width="long" value={text("name")} error={problems["name"]} onChange={write("name", "name")} />
            <SelectField label={t("grades.setup.method")} width="medium" value={text("method") || "natural"} onChange={(method) => setDraft({ ...draft, method })} options={METHODS.map((m) => ({ value: m, label: t(`grades.method.${m}`) }))} />
            {editing.category ? null : <SelectField label={t("grades.setup.parent")} width="medium" value={text("parent")} onChange={(parent) => setDraft({ ...draft, parent })} options={categoryOptions} />}
            <TextField label={t("grades.setup.drop")} hint={t("grades.setup.drop.hint")} type="number" width="number" value={text("drop")} error={problems["drop_lowest"]} onChange={write("drop", "drop_lowest")} />
            <TextField label={t("grades.setup.keep")} hint={t("grades.setup.keep.hint")} type="number" width="number" value={text("keep")} error={problems["keep_highest"]} onChange={write("keep", "keep_highest")} />
            <FormControlLabel control={<Switch checked={Boolean(draft["empty"])} onChange={(event) => setDraft({ ...draft, empty: event.target.checked })} />} label={t("grades.setup.empty")} />
          </>
        ) : (
          <>
            <TextField label={t("grades.setup.title")} required autoFocus width="long" value={text("title")} error={problems["title"]} onChange={write("title", "title")} />
            <SelectField label={t("grades.setup.category")} width="medium" value={text("category")} onChange={(category) => setDraft({ ...draft, category })} options={categoryOptions} />
            {editing?.kind === "record" && editing.record?.kind !== "activity" ? <SelectField label={t("grades.setup.type")} width="medium" value={text("type") || "value"} error={problems["grade_type"]} onChange={(type) => setDraft({ ...draft, type })} options={GRADE_TYPES.map((type) => ({ value: type, label: t(`grades.type.${type}`) }))} /> : null}
            {editing?.kind === "record" && text("type") === "scale" ? (
              choices(editing.record).length ? (
                <SelectField label={t("grades.type.scale")} width="medium" value={text("scale")} error={problems["scale"]} onChange={(scale) => (forget("scale"), setDraft({ ...draft, scale, pass: "" }))} options={choices(editing.record)} hint={itemsOf(text("scale")).join(" · ")} />
              ) : (
                <Typography color="text.secondary">{t("grades.setup.scale.none")}</Typography>
              )
            ) : null}
            <Stack direction={{ xs: "column", sm: "row" }} spacing={1.5}>
              {text("type") === "value" ? (
                <>
                  <TextField label={t("grades.setup.min")} width="number" value={text("min")} error={problems["min"]} onChange={write("min", "min")} inputProps={{ inputMode: "decimal" }} />
                  <TextField label={t("grades.setup.max")} width="number" value={text("max")} error={problems["max"]} onChange={write("max", "max")} inputProps={{ inputMode: "decimal" }} />
                </>
              ) : null}
              {text("type") === "scale" ? (
                <SelectField label={t("grades.setup.pass")} width="medium" value={text("pass") && String(Number(text("pass")))} error={problems["pass_grade"]} onChange={(pass) => (forget("pass_grade"), setDraft({ ...draft, pass }))} options={[{ value: "", label: t("grades.setup.pass.none") }, ...itemsOf(text("scale")).map((item, index) => ({ value: String(index + 1), label: item }))]} />
              ) : null}
              {text("type") === "value" ? <TextField label={t("grades.setup.pass")} width="number" value={text("pass")} error={problems["pass_grade"]} onChange={write("pass", "pass_grade")} inputProps={{ inputMode: "decimal" }} /> : null}
              <TextField label={t("grades.setup.weight")} width="number" value={text("weight")} error={problems["weight"]} onChange={write("weight", "weight")} inputProps={{ inputMode: "decimal" }} />
            </Stack>
            <FormControlLabel control={<Switch checked={Boolean(draft["extra"])} onChange={(event) => setDraft({ ...draft, extra: event.target.checked })} />} label={t("grades.setup.extra")} />
          </>
        )}
      </FormDialog>
      <ConfirmDialog
        open={removing !== null}
        title={t("grades.setup.delete.title", { name: removing?.name ?? "" })}
        confirmLabel={t("grades.setup.delete")}
        cancelLabel={t("action.cancel")}
        tone="danger"
        busy={busy}
        onConfirm={() => {
          const item = removing;
          setRemoving(null);
          if (item) void run(() => browserApi(item.kind === "record" ? `/records/records/${item.id}` : `/records/record-categories/${item.id}`, { method: "DELETE", headers: versioned(item.version) }), { done: t("grades.setup.deleted") });
        }}
        onClose={() => setRemoving(null)}
      >
        {removing?.kind === "category" ? t("grades.setup.delete.category.lead") : t("grades.setup.delete.record.lead")}
      </ConfirmDialog>
    </Stack>
  );
}
