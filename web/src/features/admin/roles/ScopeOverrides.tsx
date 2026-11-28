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
 * The permissions a category or a course changes for a role, there and below: each with the value it gives in place of
 * the one of the role; one is added in a dialog (a role, a permission found by name, a value) and taken away again.
 */

import Dialog from "@mui/material/Dialog";
import DialogActions from "@mui/material/DialogActions";
import DialogContent from "@mui/material/DialogContent";
import DialogTitle from "@mui/material/DialogTitle";
import Stack from "@mui/material/Stack";
import Typography from "@mui/material/Typography";
import { useRouter } from "next/navigation";
import { useState } from "react";

import { Button, Icon, RowList, Row, SectionCard, SelectField, StatusBadge, useToast } from "@kampus/ui";

import { browserApi } from "../../../api/browser";
import type { PermissionInfo, RoleView } from "../../../api/types";
import { useI18n } from "../../../i18n/I18nProvider";
import { moduleName } from "../names";
import { type Choice, LOOK, permissionName, roleName, valueName } from "./words";

/** An override as the server lists it. */
export interface OverrideView {
  readonly role: string;
  readonly permission: string;
  readonly value: Exclude<Choice, "none">;
  readonly version: number;
}

/** The values an override may give. */
const VALUES: readonly Exclude<Choice, "none">[] = ["allow", "deny", "forbid"];

/** `<ScopeOverrides scope={course} overrides={overrides} roles={roles} permissions={permissions} />` */
export function ScopeOverrides({ scope, overrides, roles, permissions }: { readonly scope: string; readonly overrides: readonly OverrideView[]; readonly roles: readonly RoleView[]; readonly permissions: readonly PermissionInfo[] }) {
  const { t } = useI18n();
  const router = useRouter();
  const toast = useToast();
  const [open, setOpen] = useState(false);
  const [busy, setBusy] = useState(false);
  const [draft, setDraft] = useState({ role: roles[0]?.id ?? "", permission: "", value: "allow" as Exclude<Choice, "none"> });
  const names = new Map(roles.map((r) => [r.id, roleName(t, r)]));
  const options = [...permissions]
    .sort((a, b) => moduleName(t, a.module).localeCompare(moduleName(t, b.module)) || permissionName(t, a.code).localeCompare(permissionName(t, b.code)))
    .map((p) => ({ value: p.code, label: permissionName(t, p.code), group: moduleName(t, p.module) }));

  async function put(role: string, permission: string, value: string | null, done: string) {
    setBusy(true);
    try {
      await browserApi(`/access/scopes/${scope}/overrides/${role}/${encodeURIComponent(permission)}`, { method: "PUT", body: { value } });
      toast(done, "success");
      setOpen(false);
      router.refresh();
    } catch {
      toast(t("error.generic"), "danger");
    } finally {
      setBusy(false);
    }
  }

  return (
    <SectionCard
      title={t("admin.scope.overrides.title")}
      lead={t("admin.scope.overrides.lead")}
      actions={
        <Button variant="filled" icon="add" onClick={() => setOpen(true)}>
          {t("admin.scope.overrides.add")}
        </Button>
      }
    >
      {overrides.length ? (
        <RowList label={t("admin.scope.overrides.title")}>
          {overrides.map((o) => (
            <Row
              key={`${o.role}-${o.permission}`}
              icon="tune"
              title={permissionName(t, o.permission)}
              meta={
                <Stack direction="row" spacing={1} sx={{ alignItems: "center", flexWrap: "wrap" }}>
                  <span>{names.get(o.role) ?? o.role}</span>
                  <Stack direction="row" spacing={0.5} sx={{ alignItems: "center", color: LOOK[o.value].color }}>
                    <Icon name={LOOK[o.value].icon} size="small" />
                    <StatusBadge label={valueName(t, o.value)} tone={o.value === "allow" ? "success" : o.value === "forbid" ? "danger" : "neutral"} />
                  </Stack>
                </Stack>
              }
              actions={
                <Button variant="text" tone="danger" size="small" icon="delete" busy={busy} onClick={() => void put(o.role, o.permission, null, t("admin.scope.overrides.removed"))}>
                  {t("admin.scope.overrides.remove")}
                </Button>
              }
            />
          ))}
        </RowList>
      ) : (
        <Typography color="text.secondary">{t("admin.scope.overrides.none")}</Typography>
      )}
      <Dialog open={open} onClose={() => setOpen(false)} fullWidth maxWidth="sm">
        <DialogTitle>{t("admin.scope.overrides.add")}</DialogTitle>
        <DialogContent>
          <Stack spacing={2} sx={{ pt: 1 }}>
            <SelectField label={t("admin.scope.grants.role")} width="medium" value={draft.role} onChange={(role) => setDraft({ ...draft, role })} options={roles.map((r) => ({ value: r.id, label: roleName(t, r) }))} />
            <SelectField label={t("admin.scope.overrides.permission")} value={draft.permission} onChange={(permission) => setDraft({ ...draft, permission })} options={[{ value: "", label: t("admin.scope.overrides.permission.choose"), disabled: true }, ...options]} searchPlaceholder={t("admin.tokens.permissions.search")} noMatch={t("admin.tokens.permissions.none")} />
            <SelectField label={t("admin.scope.overrides.value")} width="short" value={draft.value} onChange={(value) => setDraft({ ...draft, value: value as Exclude<Choice, "none"> })} options={VALUES.map((v) => ({ value: v, label: valueName(t, v) }))} />
          </Stack>
        </DialogContent>
        <DialogActions>
          <Button variant="text" onClick={() => setOpen(false)}>
            {t("changes.discard")}
          </Button>
          <Button variant="filled" icon="check" busy={busy} disabled={!draft.role || !draft.permission} onClick={() => void put(draft.role, draft.permission, draft.value, t("admin.scope.overrides.added"))}>
            {t("admin.scope.overrides.add")}
          </Button>
        </DialogActions>
      </Dialog>
    </SectionCard>
  );
}
