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
 * A category of the campus: its name, code, description and whether it is shown, saved from the floating bar; moved
 * under another category, or deleted once it is empty, from its head; and the roles given there, its permissions and its
 * settings in their tabs.
 */

import FormControlLabel from "@mui/material/FormControlLabel";
import Stack from "@mui/material/Stack";
import Switch from "@mui/material/Switch";
import { useRouter } from "next/navigation";
import { useMemo, useState } from "react";

import { Button, ChangesBar, ConfirmDialog, SectionCard, StatusBadge, TextField } from "@kampus/ui";

import { browserApi, versioned } from "../../../api/browser";
import type { Category } from "../../../api/types";
import { useI18n } from "../../../i18n/I18nProvider";
import { useLeaveGuard } from "../../shell/LeaveGuard";
import { PageHeader } from "../../shell/PageHeader";
import { useAction } from "../../shell/useAction";
import { useDraft } from "../../shell/useDraft";
import { categoryHome } from "../../view-as/place";
import { ViewAsButton } from "../../view-as/ViewAsButton";
import { type Reference, ReferencesEditor } from "../ReferencesEditor";
import { MoveDialog, type Moving } from "./MoveDialog";
import type { ScopeData } from "./scope-data";
import type { ScopeTab } from "./scope-tabs";
import { ScopePanel } from "./ScopePanel";
import { ScopeTabs } from "./ScopeTabs";

/** The props of `CategoryEditor`. */
export interface CategoryEditorProps {
  readonly campus: string;
  readonly category: Category;
  /** The names of the categories above it, top first. */
  readonly path: readonly string[];
  /** The identifiers other systems give the category. */
  readonly references: readonly Reference[];
  readonly tab: ScopeTab;
  readonly data: ScopeData;
  /** Whether the person may see it as other roles do. */
  readonly viewsAs?: boolean;
}

/** `<CategoryEditor campus={campus} category={category} path={["Sciences"]} tab="details" data={data} />` */
export function CategoryEditor({ campus, category, path, references, tab, data, viewsAs = false }: CategoryEditorProps) {
  const { t } = useI18n();
  const router = useRouter();
  const { busy, run, problems, forget } = useAction({ refresh: true });
  const start = useMemo(() => ({ name: category.name, code: category.code ?? "", description: category.description ?? "", shown: category.visibility.mode !== "hidden" }), [category]);
  const { draft: values, change: setValues, dirty, discard, settle } = useDraft(start);
  const [moving, setMoving] = useState<Moving | null>(null);
  const [deleting, setDeleting] = useState(false);
  const guard = useLeaveGuard(dirty);
  const text = (v: string) => (v.trim() === "" ? null : v.trim());

  const save = () =>
    run(
      async () => {
        await browserApi(`/courses/categories/${category.id}`, {
          method: "PUT",
          headers: versioned(category.version),
          body: { name: values.name.trim(), code: text(values.code), description: text(values.description), visibility: values.shown ? { mode: "shown" } : { mode: "hidden" } },
        });
        settle(values);
      },
      { done: t("admin.courses.category.saved"), otherwise: t("admin.courses.failed") },
    );

  const removal = () =>
    run(
      async () => {
        await browserApi(`/courses/categories/${category.id}`, { method: "DELETE", headers: versioned(category.version) });
        discard();
        router.push(category.parent ? `/admin/courses?category=${category.parent}` : "/admin/courses");
      },
      { done: t("admin.courses.category.deleted"), words: { "courses.category_not_empty": t("admin.courses.category.not_empty") }, refresh: false },
    ).then((done) => done || setDeleting(false));

  return (
    <Stack spacing={3}>
      <PageHeader
        title={category.name}
        lead={path.length ? t("admin.courses.under", { path: path.join(" / ") }) : t("admin.courses.at.top")}
        back={{ href: `/admin/courses?category=${category.id}`, label: t("admin.page.courses") }}
        meta={category.visibility.mode === "hidden" ? <StatusBadge label={t("admin.courses.hidden")} tone="neutral" /> : undefined}
        actions={
          <Stack direction="row" useFlexGap spacing={1} sx={{ flexWrap: "wrap" }}>
            {viewsAs ? <ViewAsButton place={{ scope: category.scope, name: category.name, home: categoryHome(category.id) }} /> : null}
            <Button variant="outlined" icon="drive_file_move" onClick={() => setMoving({ kind: "category", items: [{ id: category.id, version: category.version }], name: category.name })}>
              {t("admin.courses.category.move")}
            </Button>
            <Button variant="outlined" tone="danger" icon="delete" onClick={() => setDeleting(true)}>
              {t("admin.courses.category.delete")}
            </Button>
          </Stack>
        }
        tabs={<ScopeTabs base={`/admin/courses/categories/${category.id}`} tab={tab} label={category.name} />}
      />
      {tab !== "details" ? (
        <ScopePanel campus={campus} scope={category.scope} name={category.name} tab={tab} data={data} />
      ) : (
        <SectionCard title={t("admin.courses.section.identity")}>
          <Stack spacing={2.5}>
            <TextField label={t("admin.courses.field.name")} width="long" required value={values.name} error={problems["name"]} onChange={(event) => (forget("name"), setValues({ ...values, name: event.target.value }))} />
            <TextField label={t("admin.courses.field.code")} width="short" value={values.code} error={problems["code"]} onChange={(event) => (forget("code"), setValues({ ...values, code: event.target.value }))} />
            <TextField label={t("admin.courses.field.description")} multiline minRows={3} value={values.description} error={problems["description"]} onChange={(event) => setValues({ ...values, description: event.target.value })} />
            <FormControlLabel control={<Switch checked={values.shown} onChange={(event) => setValues({ ...values, shown: event.target.checked })} />} label={t("admin.courses.field.category.shown")} />
          </Stack>
        </SectionCard>
      )}
      {tab === "details" ? <ReferencesEditor path={`/courses/categories/${category.id}/references`} references={references} /> : null}
      <ChangesBar open={dirty} label={category.name} message={t("changes.unsaved")} saveLabel={t("admin.save")} discardLabel={t("changes.discard")} busy={busy} onSave={() => void save()} onDiscard={discard} />
      <MoveDialog
        campus={campus}
        subject={moving}
        onClose={() => setMoving(null)}
        onDone={() => {
          setMoving(null);
          router.refresh();
        }}
      />
      <ConfirmDialog
        open={deleting}
        title={t("admin.courses.delete.title", { name: category.name })}
        confirmLabel={t("admin.courses.category.delete")}
        cancelLabel={t("action.cancel")}
        busy={busy}
        onConfirm={() => void removal()}
        onClose={() => setDeleting(false)}
      >
        {t("admin.courses.category.delete.lead")}
      </ConfirmDialog>
      {guard}
    </Stack>
  );
}
