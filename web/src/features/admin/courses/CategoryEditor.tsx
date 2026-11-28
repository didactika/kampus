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
 * under another category from its head; and the roles given there, its permissions and its settings in their tabs.
 */

import FormControlLabel from "@mui/material/FormControlLabel";
import Stack from "@mui/material/Stack";
import Switch from "@mui/material/Switch";
import { useRouter } from "next/navigation";
import { useMemo, useState } from "react";

import { Button, ChangesBar, SectionCard, StatusBadge, TextField, useToast } from "@kampus/ui";

import { browserApi } from "../../../api/browser";
import { ApiError } from "../../../api/problem";
import type { Category } from "../../../api/types";
import { useI18n } from "../../../i18n/I18nProvider";
import { useLeaveGuard } from "../../shell/LeaveGuard";
import { PageHeader } from "../../shell/PageHeader";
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
}

/** `<CategoryEditor campus={campus} category={category} path={["Sciences"]} tab="details" data={data} />` */
export function CategoryEditor({ campus, category, path, references, tab, data }: CategoryEditorProps) {
  const { t } = useI18n();
  const router = useRouter();
  const toast = useToast();
  const start = useMemo(() => ({ name: category.name, code: category.code ?? "", description: category.description ?? "", shown: category.visibility.mode !== "hidden" }), [category]);
  const [values, setValues] = useState(start);
  const [busy, setBusy] = useState(false);
  const [moving, setMoving] = useState<Moving | null>(null);
  const dirty = JSON.stringify(values) !== JSON.stringify(start);
  const guard = useLeaveGuard(dirty);
  const text = (v: string) => (v.trim() === "" ? null : v.trim());

  async function save() {
    setBusy(true);
    try {
      await browserApi<Category>(`/courses/categories/${category.id}`, {
        method: "PUT",
        headers: { "If-Match": `"${category.version}"` },
        body: { name: values.name.trim(), code: text(values.code), description: text(values.description), visibility: values.shown ? { mode: "shown" } : { mode: "hidden" } },
      });
      toast(t("admin.courses.category.saved"), "success");
      router.refresh();
    } catch (error) {
      toast(error instanceof ApiError && error.status === 412 ? t("profile.conflict") : t("admin.courses.failed"), "danger");
    } finally {
      setBusy(false);
    }
  }

  return (
    <Stack spacing={3}>
      <PageHeader
        title={category.name}
        lead={path.length ? t("admin.courses.under", { path: path.join(" / ") }) : t("admin.courses.at.top")}
        back={{ href: `/admin/courses?category=${category.id}`, label: t("admin.page.courses") }}
        meta={category.visibility.mode === "hidden" ? <StatusBadge label={t("admin.courses.hidden")} tone="neutral" /> : undefined}
        actions={
          <Button variant="outlined" icon="drive_file_move" onClick={() => setMoving({ kind: "category", ids: [category.id], name: category.name })}>
            {t("admin.courses.move")}
          </Button>
        }
      />
      <ScopeTabs base={`/admin/courses/categories/${category.id}`} tab={tab} label={category.name} />
      {tab !== "details" ? (
        <ScopePanel campus={campus} scope={category.scope} kind="category" name={category.name} tab={tab} data={data} />
      ) : (
        <SectionCard title={t("admin.courses.section.identity")}>
          <Stack spacing={2.5}>
            <TextField label={t("admin.courses.field.name")} width="long" required value={values.name} onChange={(event) => setValues({ ...values, name: event.target.value })} />
            <TextField label={t("admin.courses.field.code")} width="short" value={values.code} onChange={(event) => setValues({ ...values, code: event.target.value })} />
            <TextField label={t("admin.courses.field.description")} multiline minRows={3} value={values.description} onChange={(event) => setValues({ ...values, description: event.target.value })} />
            <FormControlLabel control={<Switch checked={values.shown} onChange={(event) => setValues({ ...values, shown: event.target.checked })} />} label={t("admin.courses.field.category.shown")} />
          </Stack>
        </SectionCard>
      )}
      {tab === "details" ? <ReferencesEditor path={`/courses/categories/${category.id}/references`} references={references} /> : null}
      <ChangesBar open={dirty} label={category.name} message={t("changes.unsaved")} saveLabel={t("admin.save")} discardLabel={t("changes.discard")} busy={busy} onSave={() => void save()} onDiscard={() => setValues(start)} />
      <MoveDialog
        campus={campus}
        subject={moving}
        onClose={() => setMoving(null)}
        onDone={() => {
          setMoving(null);
          router.refresh();
        }}
      />
      {guard}
    </Stack>
  );
}
