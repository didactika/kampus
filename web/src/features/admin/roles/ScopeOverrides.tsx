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
 * The permissions a place (a category, a course, a section or an activity) changes for a role, there and below: each with the value it gives in place of
 * the one of the role; one is added in a dialog (a role, a permission found by name, a value) and taken away again.
 */

import Stack from "@mui/material/Stack";
import Typography from "@mui/material/Typography";
import { useState } from "react";

import { Button, Icon, RowList, Row, SectionCard, SelectField, StatusBadge } from "@kampus/ui";

import { browserApi, versioned } from "../../../api/browser";
import type { PermissionInfo, RoleView } from "../../../api/types";
import { useI18n } from "../../../i18n/I18nProvider";
import { componentName } from "../../../i18n/names";
import { FormDialog } from "../../shell/FormDialog";
import { useAction } from "../../shell/useAction";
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
  const { busy, run } = useAction({ refresh: true, stale: t("admin.scope.overrides.conflict"), words: { "access.no_allowance": t("admin.scope.overrides.not.theirs"), "access.override_below_lowest_kind": t("admin.scope.overrides.too.low") } });
  const [open, setOpen] = useState(false);
  const [draft, setDraft] = useState({ role: roles[0]?.id ?? "", permission: "", value: "allow" as Exclude<Choice, "none"> });
  const names = new Map(roles.map((r) => [r.id, roleName(t, r)]));
  const options = [...permissions]
    .sort((a, b) => componentName(t, a.module).localeCompare(componentName(t, b.module)) || permissionName(t, a.code).localeCompare(permissionName(t, b.code)))
    .map((p) => ({ value: p.code, label: permissionName(t, p.code), group: componentName(t, p.module) }));

  const put = (role: string, permission: string, value: string | null, done: string) =>
    run(
      async () => {
        await browserApi(`/access/scopes/${scope}/overrides/${role}/${encodeURIComponent(permission)}`, { method: "PUT", headers: versioned(overrides.find((o) => o.role === role && o.permission === permission)?.version ?? 0), body: { value } });
        setOpen(false);
      },
      { done },
    );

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
      <FormDialog open={open} title={t("admin.scope.overrides.add")} submit={t("admin.scope.overrides.add")} busy={busy} ready={Boolean(draft.role && draft.permission)} onSubmit={() => void put(draft.role, draft.permission, draft.value, t("admin.scope.overrides.added"))} onClose={() => setOpen(false)}>
        <SelectField label={t("admin.scope.grants.role")} width="medium" value={draft.role} onChange={(role) => setDraft({ ...draft, role })} options={roles.map((r) => ({ value: r.id, label: roleName(t, r) }))} />
        <SelectField label={t("admin.scope.overrides.permission")} value={draft.permission} onChange={(permission) => setDraft({ ...draft, permission })} options={[{ value: "", label: t("admin.scope.overrides.permission.choose"), disabled: true }, ...options]} searchPlaceholder={t("admin.tokens.permissions.search")} noMatch={t("admin.tokens.permissions.none")} />
        <SelectField label={t("admin.scope.overrides.value")} width="short" value={draft.value} onChange={(value) => setDraft({ ...draft, value: value as Exclude<Choice, "none"> })} options={VALUES.map((v) => ({ value: v, label: valueName(t, v) }))} />
      </FormDialog>
    </SectionCard>
  );
}
