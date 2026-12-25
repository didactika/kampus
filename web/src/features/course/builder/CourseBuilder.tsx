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
 * The content of a course edited where it is read, in the edit mode: its sections, each with its course modules, added,
 * renamed in place, shown or hidden, moved by dragging them or from their menu, duplicated, and deleted; a deleted
 * section is restored at once, and a deleted course module waits in the recycle bin of the course.
 */

import Alert from "@mui/material/Alert";
import Box from "@mui/material/Box";
import Stack from "@mui/material/Stack";
import Typography from "@mui/material/Typography";
import { useRouter } from "next/navigation";
import { useState } from "react";

import { Button, ConfirmDialog } from "@kampus/ui";

import type { CourseModule, Section } from "../../../api/types";
import { activityHref } from "../../../host/activity";
import { useI18n } from "../../../i18n/I18nProvider";
import { useAction } from "../../shell/useAction";
import { countOf, isInline } from "../inline";
import { addModule, changeModule, copyModule, deleteModule, deleteSection, moveModule, moveSection, resetModule, restoreSection, saveSection } from "./builder-api";
import { ModuleDialog, type ModuleTab } from "./ModuleDialog";
import { ModuleRow } from "./ModuleRow";
import { MoveDialog } from "./MoveDialog";
import { SectionBlock } from "./SectionBlock";
import { type SectionAsked, SectionDialog } from "./SectionDialog";
import { TypePicker } from "./TypePicker";
import { type ModuleType, typeName } from "./types";

/** The props of `CourseBuilder`. */
export interface CourseBuilderProps {
  readonly course: string;
  /** The sections, depth first. */
  readonly sections: readonly Section[];
  /** The course modules of each section, in the order of the sections. */
  readonly modules: readonly (readonly CourseModule[])[];
  readonly types: readonly ModuleType[];
  /** The groups and the grade records of the course, for the conditions that refer to them. */
  readonly groups: readonly { readonly id: string; readonly name: string }[];
  readonly records: readonly { readonly id: string; readonly title: string }[];
  /** Whether the person changes the sections, and not only what they hold. */
  readonly arranges: boolean;
  /** Whether the person may change what a role may do in a section or an activity, and so is offered it. */
  readonly governs: boolean;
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

/** `<CourseBuilder course={id} sections={sections} modules={modules} types={types} groups={groups} records={records} arranges governs />` */
export function CourseBuilder({ course, sections, modules, types, groups, records, arranges, governs }: CourseBuilderProps) {
  const { t } = useI18n();
  const router = useRouter();
  const { busy, refreshing, run } = useAction({ refresh: true, otherwise: t("builder.failed") });
  const [editing, setEditing] = useState<{ readonly module: CourseModule; readonly tab: ModuleTab } | null>(null);
  const [adding, setAdding] = useState<string | null>(null);
  const [asked, setAsked] = useState<SectionAsked | null>(null);
  const [moving, setMoving] = useState<CourseModule | null>(null);
  const [resetting, setResetting] = useState<CourseModule | null>(null);
  const [removing, setRemoving] = useState<Section | null>(null);
  const [undone, setUndone] = useState<Section | null>(null);

  const all = modules.flat();
  const nameOf = (section: Section) => section.title ?? t("builder.section.untitled");
  const typeOf = (code: string) => types.find((type) => type.code === code);
  const refer = { modules: all.map((m) => ({ id: m.id, title: m.title })), groups, records };
  const act = (change: () => Promise<unknown>, done: string) => void run(change, { done });

  const add = (type: ModuleType) => {
    const section = adding;
    setAdding(null);
    if (section) void run(async () => setEditing({ module: await addModule(section, type.code, typeName(t, type)), tab: "general" }));
  };

  const remove = (section: Section) =>
    run(async () => {
      await deleteSection(section);
      setRemoving(null);
      setUndone(section);
    });

  const reset = (module: CourseModule) =>
    run(async () => {
      await resetModule(module);
      setResetting(null);
    }, { done: t("builder.reset.done") });

  const move = (module: CourseModule, section: string) =>
    run(async () => {
      await moveModule(module, section, { at: "last" });
      setMoving(null);
    }, { done: t("builder.moved") });

  const row = (module: CourseModule, at: number, own: readonly CourseModule[]) => {
    const [before, after] = [own[at - 1], own[at + 1]];
    const place = (where: "before" | "after", sibling: CourseModule) => () => act(() => moveModule(module, module.section, { at: where, sibling: sibling.id }), t("builder.moved"));
    return (
      <ModuleRow
        key={module.id}
        course={course}
        module={module}
        type={typeOf(module.type)}
        busy={busy || refreshing}
        onRename={(title) => run(() => changeModule(module, { title }))}
        onEdit={() => setEditing({ module, tab: "general" })}
        onAccess={() => setEditing({ module, tab: "access" })}
        onShow={(shown) => act(() => changeModule(module, { shown }), t("builder.module.saved"))}
        onCopy={() => act(() => copyModule(module, module.section), t("builder.copied"))}
        onReset={() => setResetting(module)}
        onDelete={() => act(() => deleteModule(module), t("builder.binned"))}
        onUp={before && place("before", before)}
        onDown={after && place("after", after)}
        onMove={sections.length > 1 ? () => setMoving(module) : undefined}
        permissions={governs ? activityHref(course, module.id, "permissions") : undefined}
        // What is dragged onto a course module goes before it, in its section.
        onDropBefore={(dragged) => {
          const from = all.find((one) => one.id === dragged);
          if (from) act(() => moveModule(from, module.section, { at: "before", sibling: module.id }), t("builder.moved"));
        }}
      />
    );
  };

  return (
    <Stack spacing={1.5} component="section" aria-label={t("builder.title")}>
      {undone ? (
        <Alert
          severity="info"
          action={
            <Button variant="text" size="small" busy={busy} onClick={() => void run(() => restoreSection(undone.id), { done: t("builder.section.restored") }).then((done) => done && setUndone(null))}>
              {t("builder.restore")}
            </Button>
          }
          onClose={() => setUndone(null)}
        >
          {t("builder.section.deleted", { name: nameOf(undone) })}
        </Alert>
      ) : null}
      {sections.length === 0 ? <Typography color="text.secondary">{t("builder.empty")}</Typography> : null}
      {sections.map((section, index) => {
        const own = modules[index] ?? [];
        const family = sections.filter((s) => s.parent === section.parent);
        const at = family.findIndex((s) => s.id === section.id);
        const [before, after] = [family[at - 1], family[at + 1]];
        const place = (where: "before" | "after", sibling: Section) => () => act(() => moveSection(section, section.parent, { at: where, sibling: sibling.id }), t("builder.moved"));
        return (
          <SectionBlock
            key={section.id}
            section={section}
            name={nameOf(section)}
            number={index + 1}
            count={countOf(own, (module) => isInline(typeOf(module.type)))}
            depth={depthOf(section, sections)}
            busy={busy}
            editable={arranges}
            onAdd={() => setAdding(section.id)}
            onRename={(title) => run(() => saveSection(section, { title }))}
            onEdit={() => setAsked({ section, parent: section.parent })}
            onShow={(shown) => act(() => saveSection(section, { shown }), t("builder.section.saved"))}
            onInside={() => setAsked({ section: null, parent: section.id })}
            onDelete={() => setRemoving(section)}
            onUp={before && place("before", before)}
            onDown={after && place("after", after)}
            permissions={governs ? `/courses/${course}/sections/${section.id}/permissions` : undefined}
            onDropped={(dragged) => {
              const module = all.find((one) => one.id === dragged.module);
              const other = sections.find((one) => one.id === dragged.section);
              if (module) act(() => moveModule(module, section.id, { at: "last" }), t("builder.moved"));
              else if (arranges && other && other.id !== section.id) act(() => moveSection(other, section.parent, { at: "before", sibling: section.id }), t("builder.moved"));
            }}
          >
            {own.length ? (
              <Box component="ul" aria-label={t("builder.modules.of", { name: nameOf(section) })} sx={{ listStyle: "none", m: 0, p: 0, display: "grid", gap: 1 }}>
                {own.map(row)}
              </Box>
            ) : null}
          </SectionBlock>
        );
      })}
      {arranges ? (
        <Box>
          <Button variant="tonal" icon="add" onClick={() => setAsked({ section: null, parent: null })}>
            {t("builder.section.add")}
          </Button>
        </Box>
      ) : null}

      <TypePicker types={types} open={adding !== null} onClose={() => setAdding(null)} onChoose={add} />
      <ModuleDialog
        module={editing?.module ?? null}
        type={editing ? typeOf(editing.module.type) : undefined}
        refer={refer}
        start={editing?.tab}
        onClose={() => setEditing(null)}
        onSaved={() => {
          setEditing(null);
          router.refresh();
        }}
      />
      <MoveDialog module={moving} sections={sections.map((section) => ({ id: section.id, name: nameOf(section) }))} busy={busy} onMove={(section) => moving && void move(moving, section)} onClose={() => setMoving(null)} />
      <SectionDialog
        course={course}
        asked={asked}
        // What a section holds cannot be asked for to open it.
        refer={{ ...refer, modules: refer.modules.filter((m) => all.find((one) => one.id === m.id)?.section !== asked?.section?.id) }}
        onClose={() => setAsked(null)}
      />
      <ConfirmDialog
        open={resetting !== null}
        title={t("builder.reset.title", { name: resetting?.title ?? "" })}
        confirmLabel={t("builder.reset")}
        cancelLabel={t("action.cancel")}
        tone="danger"
        busy={busy}
        onConfirm={() => resetting && void reset(resetting)}
        onClose={() => setResetting(null)}
      >
        {t("builder.reset.lead")}
      </ConfirmDialog>
      <ConfirmDialog
        open={removing !== null}
        title={t("builder.section.delete.title", { name: removing ? nameOf(removing) : "" })}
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
