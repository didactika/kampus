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
 * The courses of the campus by category: the tree of categories beside the courses of the one chosen. A category
 * opens to show the ones under it; a category or a course is created from the head of the page, in the category chosen.
 * A course or a category dragged onto a category of the tree moves there (a category dropped on the tree itself goes to
 * its top).
 */

import Box from "@mui/material/Box";
import ButtonBase from "@mui/material/ButtonBase";
import IconButton from "@mui/material/IconButton";
import Stack from "@mui/material/Stack";
import Typography from "@mui/material/Typography";
import Link from "next/link";
import { useRouter } from "next/navigation";
import { useEffect, useState } from "react";

import { Button, Icon, TextField, useToast } from "@kampus/ui";

import { browserApi } from "../../../api/browser";
import type { Category, Course, CoursePage } from "../../../api/types";
import { useI18n } from "../../../i18n/I18nProvider";
import type { Served } from "../../lists/usePagedRead";
import { FormDialog } from "../../shell/FormDialog";
import { PageHeader } from "../../shell/PageHeader";
import { useAction } from "../../shell/useAction";
import { CategoryCourses } from "./CategoryCourses";
import { TOP } from "./CategoryPicker";
import { DRAGGED, drag, draggedOf, type Dragged } from "./dragging";
import { move } from "./MoveDialog";
import { useCategories } from "./useCategories";

/** The props of `CourseBrowser`. */
export interface CourseBrowserProps {
  readonly campus: string;
  readonly top: readonly Category[];
  /** The category chosen, with the categories above it, top first. */
  readonly trail: readonly Category[];
  /** The first page of its courses, and where the server read it. */
  readonly courses: Served<CoursePage> | null;
}

/** What a drop on a category of the tree does: moves the course or the category dragged there. */
type Dropping = (target: string | null, dragged: Dragged) => void;

/** A category of the tree and, once opened, the ones under it; a course or another category is dropped on it. */
function Node({ campus, category, chosen, open: initial, depth, revision, onDrop }: { readonly campus: string; readonly category: Category; readonly chosen: readonly string[]; readonly open: boolean; readonly depth: number; readonly revision: unknown; readonly onDrop: Dropping }) {
  const { t } = useI18n();
  const [open, setOpen] = useState(initial);
  const [over, setOver] = useState(false);
  const { data: children } = useCategories(campus, category.id, open, revision);
  const here = chosen[chosen.length - 1] === category.id;
  // The tree opens down to the category chosen, however it was reached.
  useEffect(() => {
    if (initial) setOpen(true);
  }, [initial]);
  return (
    <li>
      <Box
        draggable
        onDragStart={(event) => drag(event.dataTransfer, "category", category)}
        onDragOver={(event) => {
          if (![...event.dataTransfer.types].some((type) => type === DRAGGED.course || type === DRAGGED.category)) return;
          event.preventDefault();
          event.stopPropagation();
          setOver(true);
        }}
        onDragLeave={() => setOver(false)}
        onDrop={(event) => {
          event.preventDefault();
          event.stopPropagation();
          setOver(false);
          const dragged = draggedOf(event.dataTransfer);
          if (dragged && dragged.id !== category.id) onDrop(category.id, dragged);
        }}
        sx={{ display: "flex", alignItems: "center", pl: depth * 1.5, borderRadius: "var(--k-shape-borderRadius)", outline: over ? 2 : 0, outlineColor: "primary.main", outlineStyle: "dashed" }}
      >
        <IconButton size="small" aria-label={open ? t("admin.courses.close", { name: category.name }) : t("admin.courses.open", { name: category.name })} aria-expanded={open} onClick={() => setOpen(!open)}>
          <Icon name={open ? "keyboard_arrow_down" : "chevron_right"} size="small" />
        </IconButton>
        <ButtonBase
          component={Link}
          href={`/admin/courses?category=${category.id}`}
          aria-current={here ? "page" : undefined}
          sx={{ flex: 1, justifyContent: "flex-start", gap: 1, px: 1, py: 0.75, borderRadius: "var(--k-shape-borderRadius)", textAlign: "start", typography: "body2", fontWeight: here ? 700 : 500, bgcolor: here ? "color-mix(in srgb, var(--k-palette-primary-main) 12%, transparent)" : "transparent", "&:hover": { bgcolor: "action.hover" } }}
        >
          <Icon name="category" size="small" />
          <Box component="span" sx={{ overflow: "hidden", textOverflow: "ellipsis", whiteSpace: "nowrap" }}>
            {category.name}
          </Box>
        </ButtonBase>
      </Box>
      {open && children?.length ? (
        <Box component="ul" sx={{ listStyle: "none", m: 0, p: 0 }}>
          {children.map((child) => (
            <Node key={child.id} campus={campus} category={child} chosen={chosen} open={chosen.includes(child.id) && chosen[chosen.length - 1] !== child.id} depth={depth + 1} revision={revision} onDrop={onDrop} />
          ))}
        </Box>
      ) : null}
    </li>
  );
}

/** `<CourseBrowser campus={campus} top={top} trail={trail} courses={courses} />` */
export function CourseBrowser({ campus, top, trail, courses }: CourseBrowserProps) {
  const { t } = useI18n();
  const router = useRouter();
  const toast = useToast();
  const { busy, run, problems, forget } = useAction({ refresh: true });
  const chosen = trail.map((c) => c.id);
  const current = trail[trail.length - 1] ?? null;
  const [creating, setCreating] = useState<"category" | "course" | null>(null);
  const [fields, setFields] = useState({ name: "", short: "", code: "" });

  /** A drop on the tree: the course or the category dragged moves there, last among its new siblings. */
  const dropped: Dropping = (target, dragged) => {
    void (async () => {
      const failed = await move({ kind: dragged.kind, items: [dragged] }, target ?? TOP);
      toast(failed ? t("admin.courses.move.partial", { n: failed }) : t(`admin.courses.move.done.${dragged.kind}`, { n: 1 }), failed ? "danger" : "success");
      router.refresh();
    })();
  };

  const create = () =>
    run(
      async () => {
        const name = fields.name.trim();
        const code = fields.code.trim() || null;
        if (creating === "category") {
          const made = await browserApi<Category>(`/courses/campuses/${campus}/categories`, { method: "POST", body: { parent: current?.id ?? null, name, code } });
          router.push(`/admin/courses?category=${made.id}`);
        } else if (current) {
          const made = await browserApi<Course>(`/courses/categories/${current.id}/courses`, { method: "POST", body: { full_name: name, short_name: fields.short.trim() || name, code } });
          router.push(`/courses/${made.id}/settings`);
        }
        setCreating(null);
        setFields({ name: "", short: "", code: "" });
      },
      { done: creating === "category" ? t("admin.courses.category.made") : t("admin.courses.course.made"), otherwise: t("admin.courses.failed") },
    );

  return (
    <Stack spacing={2.5}>
      <PageHeader
        title={t("admin.page.courses")}
        lead={t("admin.page.courses.lead")}
        actions={
          <Stack direction="row" spacing={1} sx={{ flexWrap: "wrap" }}>
            {current ? (
              <Button variant="text" icon="edit" href={`/admin/courses/categories/${current.id}`}>
                {t("admin.courses.category.edit")}
              </Button>
            ) : null}
            <Button variant="outlined" icon="category" onClick={() => setCreating("category")}>
              {current ? t("admin.courses.category.new.under") : t("admin.courses.category.new")}
            </Button>
            {current ? (
              <Button variant="filled" icon="add" onClick={() => setCreating("course")}>
                {t("admin.courses.course.new")}
              </Button>
            ) : null}
          </Stack>
        }
      />
      <Box sx={{ display: "grid", gap: 2.5, gridTemplateColumns: { xs: "minmax(0, 1fr)", lg: "280px minmax(0, 1fr)" }, alignItems: "start" }}>
        <Box
          component="nav"
          aria-label={t("admin.courses.tree")}
          onDragOver={(event) => {
            if ([...event.dataTransfer.types].includes(DRAGGED.category)) event.preventDefault();
          }}
          onDrop={(event) => {
            event.preventDefault();
            const dragged = draggedOf(event.dataTransfer);
            if (dragged?.kind === "category") dropped(null, dragged);
          }}
          sx={{ border: 1, borderColor: "divider", borderRadius: "var(--k-shape-large)", bgcolor: "background.paper", p: 1, maxBlockSize: { lg: "70vh" }, overflowY: "auto" }}
        >
          <Typography variant="caption" color="text.secondary" component="p" sx={{ px: 1, pb: 0.5 }}>
            {t("admin.courses.tree.drag")}
          </Typography>
          {top.length ? (
            <Box component="ul" sx={{ listStyle: "none", m: 0, p: 0 }}>
              {top.map((category) => (
                <Node key={category.id} campus={campus} category={category} chosen={chosen} open={chosen.includes(category.id) && chosen[chosen.length - 1] !== category.id} depth={0} revision={top} onDrop={dropped} />
              ))}
            </Box>
          ) : (
            <Typography variant="body2" color="text.secondary" sx={{ p: 2 }}>
              {t("admin.courses.tree.none")}
            </Typography>
          )}
        </Box>
        <Box sx={{ minInlineSize: 0 }}>
          {!current || !courses ? (
            <Typography color="text.secondary" sx={{ p: 3, border: 1, borderStyle: "dashed", borderColor: "divider", borderRadius: "var(--k-shape-large)", textAlign: "center" }}>
              {t("admin.courses.choose")}
            </Typography>
          ) : (
            <CategoryCourses key={current.id} campus={campus} category={current} first={courses} />
          )}
        </Box>
      </Box>
      <FormDialog
        open={creating !== null}
        title={creating === "course" ? t("admin.courses.course.new") : current ? t("admin.courses.category.new.under") : t("admin.courses.category.new")}
        lead={current ? t("admin.courses.in", { name: current.name }) : undefined}
        submit={t("admin.courses.create")}
        icon="add"
        maxWidth="xs"
        busy={busy}
        ready={Boolean(fields.name.trim())}
        onSubmit={() => void create()}
        onClose={() => setCreating(null)}
      >
        <TextField label={creating === "course" ? t("admin.courses.field.full_name") : t("admin.courses.field.name")} required autoFocus value={fields.name} error={problems["name"] ?? problems["full_name"]} onChange={(event) => (forget(), setFields({ ...fields, name: event.target.value }))} />
        {creating === "course" ? (
          <TextField label={t("admin.courses.field.short_name")} hint={t("admin.courses.field.short_name.hint")} width="medium" value={fields.short} error={problems["short_name"]} onChange={(event) => (forget("short_name"), setFields({ ...fields, short: event.target.value }))} />
        ) : null}
        <TextField label={t("admin.courses.field.code")} hint={t("admin.courses.field.code.hint")} width="short" value={fields.code} error={problems["code"]} onChange={(event) => (forget("code"), setFields({ ...fields, code: event.target.value }))} />
      </FormDialog>
    </Stack>
  );
}
