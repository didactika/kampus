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
 * The editor of the content of a course: its sections, each with its course modules, added, renamed, shown or hidden,
 * moved by dragging them (or with the arrows, from the keyboard), copied, and deleted; a deleted section is restored
 * at once, and a deleted course module waits in the recycle bin of the course.
 */

import Box from "@mui/material/Box";
import FormControlLabel from "@mui/material/FormControlLabel";
import Stack from "@mui/material/Stack";
import Switch from "@mui/material/Switch";
import Typography from "@mui/material/Typography";
import Alert from "@mui/material/Alert";
import { useRouter } from "next/navigation";
import { useState } from "react";

import { Button, ConfirmDialog, Icon, RowList, Row, SectionCard, StatusBadge, TextField } from "@kampus/ui";

import { browserApi } from "../../../api/browser";
import type { CourseModule, Section } from "../../../api/types";
import { useI18n } from "../../../i18n/I18nProvider";
import { FormDialog } from "../../shell/FormDialog";
import { PageHeader } from "../../shell/PageHeader";
import { useAction } from "../../shell/useAction";
import { AccessFields } from "./AccessFields";
import { addModule, addSection, copyModule, deleteModule, deleteSection, emptyFromBin, moveModule, moveSection, restoreModule, restoreSection, saveSection } from "./builder-api";
import { type Access, conditionsOf } from "./conditions";
import { DRAGGED_MODULE, ModuleRow } from "./ModuleRow";
import { ModuleDialog } from "./ModuleDialog";
import { TypePicker } from "./TypePicker";
import { type BinItem, type ModuleType, typeName } from "./types";

/** The kind of what a section carries when dragged. */
const DRAGGED_SECTION = "application/x-kampus-section";

/** The props of `CourseBuilder`. */
export interface CourseBuilderProps {
  readonly course: { readonly id: string; readonly full_name: string };
  /** The sections, depth first. */
  readonly sections: readonly Section[];
  /** The course modules of each section, by section. */
  readonly modules: Readonly<Record<string, readonly CourseModule[]>>;
  readonly types: readonly ModuleType[];
  readonly bin: readonly BinItem[];
  /** The groups and the grade records of the course, for the conditions that refer to them. */
  readonly groups: readonly { readonly id: string; readonly name: string }[];
  readonly records: readonly { readonly id: string; readonly title: string }[];
  /** Whether the person may change what a role may do in a section or an activity, and so is offered it. */
  readonly governs?: boolean;
}

/** How deep a section is, from the top of the course. */
function depthOf(section: Section, all: readonly Section[]): number {
  let depth = 0;
  let parent = section.parent;
  while (parent) {
    depth += 1;
    parent = all.find((s) => s.id === parent)?.parent ?? null;
  }
  return depth;
}

/** `<CourseBuilder course={course} sections={sections} modules={modules} types={types} bin={bin} />` */
export function CourseBuilder({ course, sections, modules, types, bin, groups, records, governs = false }: CourseBuilderProps) {
  const { t, relative } = useI18n();
  const router = useRouter();
  const { busy, run, problems, forget } = useAction({ refresh: true, otherwise: t("builder.failed") });
  const [editing, setEditing] = useState<CourseModule | null>(null);
  const [adding, setAdding] = useState<string | null>(null);
  const [naming, setNaming] = useState<{ readonly section: Section | null; readonly parent: string | null } | null>(null);
  /** What was changed of who may open the section being edited. */
  const [access, setAccess] = useState<Access | null>(null);
  const [names, setNames] = useState({ title: "", summary: "", shown: true });
  const [removing, setRemoving] = useState<Section | null>(null);
  const [undone, setUndone] = useState<Section | null>(null);
  const [purging, setPurging] = useState<BinItem | null>(null);
  const typeOf = (code: string) => types.find((type) => type.code === code);
  const moduleById = (id: string) => Object.values(modules).flat().find((m) => m.id === id);
  const refer = { modules: Object.values(modules).flat().map((m) => ({ id: m.id, title: m.title })), groups, records };
  const siblings = (section: Section) => sections.filter((s) => s.parent === section.parent);

  /** The page of the permissions of a section or an activity. */
  const permissionsOf = (item: string) => `/courses/${course.id}/content/permissions/${item}`;

  const act = (change: () => Promise<unknown>, done: string) => run(change, { done });

  const add = (type: ModuleType) => {
    const section = adding;
    setAdding(null);
    if (section) void run(async () => setEditing(await addModule(section, type.code, typeName(t, type))));
  };

  const name = () =>
    naming &&
    run(
      async () => {
        const { section, parent } = naming;
        if (!section) await addSection(course.id, names.title.trim(), parent);
        else {
          // The access goes first: a section saved has a new version, and another try would find it changed.
          const conditions = conditionsOf(access);
          if (conditions !== undefined) await browserApi(`/activities/sections/${section.id}/conditions`, { method: "PUT", body: conditions });
          await saveSection(section, { title: names.title.trim() || null, summary: names.summary.trim() || null, shown: names.shown });
        }
        setNaming(null);
      },
      { done: naming.section ? t("builder.section.saved") : t("builder.section.added") },
    );

  const remove = (section: Section) =>
    run(async () => {
      await deleteSection(section);
      setRemoving(null);
      setUndone(section);
    });

  /** A course module dragged onto another goes before it, in its section. */
  const dropBefore = (target: CourseModule) => (dragged: string) => {
    const moving = moduleById(dragged);
    if (moving) void act(() => moveModule(moving, target.section, { at: "before", sibling: target.id }), t("builder.moved"));
  };

  return (
    <Stack spacing={2.5}>
      <PageHeader
        title={t("builder.title")}
        lead={course.full_name}
        back={{ href: `/courses/${course.id}`, label: t("builder.back") }}
        actions={
          <Button
            variant="filled"
            icon="add"
            onClick={() => {
              setNames({ title: "", summary: "", shown: true });
              setNaming({ section: null, parent: null });
            }}
          >
            {t("builder.section.add")}
          </Button>
        }
      />
      {undone ? (
        <Alert
          severity="info"
          action={
            <Button variant="text" size="small" busy={busy} onClick={() => void act(() => restoreSection(undone.id), t("builder.section.restored")).then((done) => done && setUndone(null))}>
              {t("builder.restore")}
            </Button>
          }
          onClose={() => setUndone(null)}
        >
          {t("builder.section.deleted", { name: undone.title ?? t("builder.section.untitled") })}
        </Alert>
      ) : null}
      {sections.length === 0 ? <Typography color="text.secondary">{t("builder.empty")}</Typography> : null}
      {sections.map((section) => {
        const own = modules[section.id] ?? [];
        const family = siblings(section);
        const at = family.findIndex((s) => s.id === section.id);
        return (
          <Box
            key={section.id}
            sx={{ ml: depthOf(section, sections) * 3 }}
            onDragOver={(event) => {
              const types_ = [...event.dataTransfer.types];
              if (types_.includes(DRAGGED_MODULE) || types_.includes(DRAGGED_SECTION)) event.preventDefault();
            }}
            onDrop={(event) => {
              event.preventDefault();
              const dragged = event.dataTransfer.getData(DRAGGED_MODULE);
              const moving = dragged ? moduleById(dragged) : undefined;
              if (moving) {
                void act(() => moveModule(moving, section.id, { at: "last" }), t("builder.moved"));
                return;
              }
              const draggedSection = sections.find((s) => s.id === event.dataTransfer.getData(DRAGGED_SECTION));
              if (draggedSection && draggedSection.id !== section.id) void act(() => moveSection(draggedSection, section.parent, { at: "before", sibling: section.id }), t("builder.moved"));
            }}
          >
            <SectionCard
              title={section.title ?? t("builder.section.untitled")}
              lead={section.summary ?? undefined}
              actions={
                <Stack direction="row" spacing={0.5} sx={{ alignItems: "center", flexWrap: "wrap" }}>
                  {section.visibility.mode === "hidden" ? <StatusBadge label={t("builder.hidden")} tone="neutral" /> : null}
                  <Box
                    component="span"
                    draggable
                    role="img"
                    aria-label={t("builder.section.drag", { name: section.title ?? t("builder.section.untitled") })}
                    onDragStart={(event) => {
                      event.dataTransfer.setData(DRAGGED_SECTION, section.id);
                      event.dataTransfer.effectAllowed = "move";
                    }}
                    sx={{ display: "inline-flex", cursor: "grab", color: "text.secondary", px: 0.5 }}
                  >
                    <Icon name="drag_indicator" size="small" />
                  </Box>
                  {at > 0 ? (
                    <Button variant="text" size="small" icon="arrow_upward" busy={busy} onClick={() => void act(() => moveSection(section, section.parent, { at: "before", sibling: family[at - 1]!.id }), t("builder.moved"))}>
                      {t("builder.up")}
                    </Button>
                  ) : null}
                  {at < family.length - 1 ? (
                    <Button variant="text" size="small" icon="arrow_downward" busy={busy} onClick={() => void act(() => moveSection(section, section.parent, { at: "after", sibling: family[at + 1]!.id }), t("builder.moved"))}>
                      {t("builder.down")}
                    </Button>
                  ) : null}
                  <Button
                    variant="text"
                    size="small"
                    icon="edit"
                    onClick={() => {
                      setAccess(null);
                      setNames({ title: section.title ?? "", summary: section.summary ?? "", shown: section.visibility.mode !== "hidden" });
                      setNaming({ section, parent: section.parent });
                    }}
                  >
                    {t("builder.edit")}
                  </Button>
                  <Button
                    variant="text"
                    size="small"
                    icon="subdirectory_arrow_right"
                    onClick={() => {
                      setNames({ title: "", summary: "", shown: true });
                      setNaming({ section: null, parent: section.id });
                    }}
                  >
                    {t("builder.section.sub")}
                  </Button>
                  {governs ? (
                    <Button variant="text" size="small" icon="shield_person" href={permissionsOf(section.id)}>
                      {t("builder.permissions")}
                    </Button>
                  ) : null}
                  <Button variant="text" size="small" tone="danger" icon="delete" onClick={() => setRemoving(section)}>
                    {t("builder.delete")}
                  </Button>
                </Stack>
              }
            >
              <Stack spacing={1}>
                {own.length ? (
                  <Box component="ul" aria-label={t("builder.modules.of", { name: section.title ?? t("builder.section.untitled") })} sx={{ listStyle: "none", m: 0, p: 0, display: "grid", gap: 1 }}>
                    {own.map((module, index) => (
                      <ModuleRow
                        key={module.id}
                        module={module}
                        type={typeOf(module.type)}
                        busy={busy}
                        onEdit={() => setEditing(module)}
                        onCopy={() => void act(() => copyModule(module, section.id), t("builder.copied"))}
                        onDelete={() => void act(() => deleteModule(module), t("builder.binned"))}
                        onUp={index > 0 ? () => void act(() => moveModule(module, section.id, { at: "before", sibling: own[index - 1]!.id }), t("builder.moved")) : undefined}
                        onDown={index < own.length - 1 ? () => void act(() => moveModule(module, section.id, { at: "after", sibling: own[index + 1]!.id }), t("builder.moved")) : undefined}
                        permissions={governs ? permissionsOf(module.id) : undefined}
                        onDropBefore={dropBefore(module)}
                      />
                    ))}
                  </Box>
                ) : (
                  <Typography variant="body2" color="text.secondary" sx={{ p: 2, border: 1, borderStyle: "dashed", borderColor: "divider", borderRadius: "var(--k-shape-borderRadius)", textAlign: "center" }}>
                    {t("builder.section.empty")}
                  </Typography>
                )}
                <Box>
                  <Button variant="outlined" icon="add" busy={busy} onClick={() => setAdding(section.id)}>
                    {t("builder.add")}
                  </Button>
                </Box>
              </Stack>
            </SectionCard>
          </Box>
        );
      })}
      <SectionCard icon="delete" title={t("builder.bin")} lead={t("builder.bin.lead")}>
        {bin.length ? (
          <RowList label={t("builder.bin")}>
            {bin.map((item) => (
              <Row
                key={item.module}
                icon="delete"
                title={item.title}
                meta={<span suppressHydrationWarning>{t("builder.bin.until", { when: relative(item.expires_at) })}</span>}
                actions={
                  <Stack direction="row" spacing={0.5}>
                    <Button variant="text" size="small" icon="restore_from_trash" busy={busy} onClick={() => void act(() => restoreModule(item.module), t("builder.restored"))}>
                      {t("builder.restore")}
                    </Button>
                    <Button variant="text" size="small" tone="danger" icon="delete_forever" busy={busy} onClick={() => setPurging(item)}>
                      {t("builder.purge")}
                    </Button>
                  </Stack>
                }
              />
            ))}
          </RowList>
        ) : (
          <Typography variant="body2" color="text.secondary">
            {t("builder.bin.empty")}
          </Typography>
        )}
      </SectionCard>
      <TypePicker types={types} open={adding !== null} onClose={() => setAdding(null)} onChoose={add} />
      <ModuleDialog
        module={editing}
        type={editing ? typeOf(editing.type) : undefined}
        refer={refer}
        onClose={() => setEditing(null)}
        onSaved={() => {
          setEditing(null);
          router.refresh();
        }}
      />
      <FormDialog
        open={naming !== null}
        title={naming?.section ? t("builder.section.edit") : naming?.parent ? t("builder.section.sub") : t("builder.section.add")}
        maxWidth={naming?.section ? "md" : "sm"}
        submit={naming?.section ? t("builder.save") : t("builder.section.create")}
        busy={busy}
        ready={Boolean(names.title.trim())}
        onSubmit={() => void name()}
        onClose={() => setNaming(null)}
      >
        <TextField label={t("builder.section.title")} required autoFocus width="long" value={names.title} error={problems["title"]} onChange={(event) => (forget("title"), setNames({ ...names, title: event.target.value }))} />
        {naming?.section ? (
          <>
            <TextField label={t("builder.section.summary")} multiline minRows={2} value={names.summary} error={problems["summary"]} onChange={(event) => (forget("summary"), setNames({ ...names, summary: event.target.value }))} />
            <FormControlLabel control={<Switch checked={names.shown} onChange={(event) => setNames({ ...names, shown: event.target.checked })} />} label={t("builder.section.shown")} />
            <Typography variant="h4" component="h3">
              {t("builder.module.access")}
            </Typography>
            <AccessFields
              address={`/activities/sections/${naming.section.id}/conditions`}
              lead={t("builder.section.access.lead")}
              access={access}
              refer={{ ...refer, modules: refer.modules.filter((m) => !(modules[naming.section!.id] ?? []).some((own) => own.id === m.id)) }}
              onChange={setAccess}
            />
          </>
        ) : null}
      </FormDialog>
      <ConfirmDialog
        open={purging !== null}
        title={t("builder.purge.title", { name: purging?.title ?? "" })}
        confirmLabel={t("builder.purge")}
        cancelLabel={t("action.cancel")}
        tone="danger"
        busy={busy}
        onConfirm={() => {
          if (purging) void act(() => emptyFromBin(purging.module), t("builder.purged")).then((done) => done && setPurging(null));
        }}
        onClose={() => setPurging(null)}
      >
        {t("builder.purge.lead")}
      </ConfirmDialog>
      <ConfirmDialog
        open={removing !== null}
        title={t("builder.section.delete.title", { name: removing?.title ?? t("builder.section.untitled") })}
        confirmLabel={t("builder.delete")}
        cancelLabel={t("action.cancel")}
        tone="danger"
        busy={busy}
        onConfirm={() => removing && void remove(removing)}
        onClose={() => setRemoving(null)}
      >
        {t("builder.section.delete.lead")}
      </ConfirmDialog>
    </Stack>
  );
}
