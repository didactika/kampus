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
 * A role of the campus: its name, where it is assigned and whom it may act on; the value it gives each permission,
 * grouped by the module that declares them and found by words of their code; all of it saved at once from the floating
 * bar, and only over the role that was read. Whether it asks for a second factor changes at once.
 */

import Box from "@mui/material/Box";
import FormControlLabel from "@mui/material/FormControlLabel";
import InputAdornment from "@mui/material/InputAdornment";
import Stack from "@mui/material/Stack";
import Switch from "@mui/material/Switch";
import ToggleButton from "@mui/material/ToggleButton";
import ToggleButtonGroup from "@mui/material/ToggleButtonGroup";
import Tooltip from "@mui/material/Tooltip";
import Typography from "@mui/material/Typography";
import { useMemo, useState } from "react";

import { ChangesBar, Icon, SectionCard, TextField } from "@kampus/ui";

import { browserApi, versioned } from "../../../api/browser";
import type { PermissionInfo, RoleView } from "../../../api/types";
import { useI18n } from "../../../i18n/I18nProvider";
import { componentName } from "../../../i18n/names";
import { PageHeader } from "../../shell/PageHeader";
import { useLeaveGuard } from "../../shell/LeaveGuard";
import { useAction } from "../../shell/useAction";
import { DeleteRole } from "./DeleteRole";
import type { MembersPage } from "./members";
import { changeOf, type RoleDraft, UNTOUCHED, valueIn } from "./role-draft";
import { RoleMembers } from "./RoleMembers";
import { RoleTemplate } from "./RoleTemplate";
import { RoleUse } from "./RoleUse";
import { CHOICES, type Choice, LOOK, permissionName, roleName, valueName } from "./words";

/** The props of `RoleEditor`. */
export interface RoleEditorProps {
  readonly campus: string;
  readonly role: RoleView;
  /** The roles of the campus, this one among them. */
  readonly roles: readonly RoleView[];
  readonly permissions: readonly PermissionInfo[];
  /** The first page of the people who hold the role in the campus itself. */
  readonly members: MembersPage;
}

/** `<RoleEditor campus={campus} role={role} roles={roles} permissions={permissions} members={members} />` */
export function RoleEditor({ campus, role, roles, permissions, members }: RoleEditorProps) {
  const { t } = useI18n();
  const { busy, run, problems, forget } = useAction({
    refresh: true,
    stale: t("admin.roles.conflict"),
    words: { "access.role_name_taken": t("admin.roles.name.taken"), "access.campus_unmanaged": t("admin.roles.unmanaged") },
  });
  const [query, setQuery] = useState("");
  const [draft, setDraft] = useState<RoleDraft>(UNTOUCHED);
  const { change, count } = changeOf(role, roleName(t, role), draft);
  const guard = useLeaveGuard(count > 0);

  const groups = useMemo(() => {
    const words = query.trim().toLowerCase();
    const byModule = new Map<string, PermissionInfo[]>();
    for (const permission of permissions) {
      if (words && !`${permission.code} ${permissionName(t, permission.code)} ${componentName(t, permission.module)}`.toLowerCase().includes(words)) continue;
      byModule.set(permission.module, [...(byModule.get(permission.module) ?? []), permission]);
    }
    return [...byModule.entries()].sort(([a], [b]) => componentName(t, a).localeCompare(componentName(t, b)));
  }, [permissions, query, t]);

  const choose = (code: string, value: Choice) => setDraft((current) => ({ ...current, values: new Map(current.values).set(code, value) }));

  /** Saves everything changed, or nothing when someone else changed the role meanwhile. */
  const save = () => run(() => browserApi(`/access/roles/${role.id}`, { method: "PATCH", headers: versioned(role.version), body: change }).then(() => setDraft(UNTOUCHED)), { done: t("admin.roles.saved.all") });

  const factor = (required: boolean) => run(() => browserApi(`/access/roles/${role.id}/second-factor`, { method: "PUT", headers: versioned(role.version), body: { required } }), { done: t("admin.roles.saved") });

  return (
    <Stack spacing={2.5}>
      <PageHeader
        title={roleName(t, role)}
        lead={t("admin.roles.lead", { where: role.kinds.map((k) => t(`admin.roles.kind.${k}`)).join(", ") || "—" })}
        back={{ href: "/admin/roles", label: t("admin.page.roles") }}
        actions={
          <>
            <FormControlLabel
              control={<Switch checked={role.second_factor_required} disabled={busy} onChange={(event) => void factor(event.target.checked)} />}
              label={t("admin.roles.factor.ask")}
            />
            <RoleTemplate role={role} />
            {role.standard ? null : <DeleteRole role={role} />}
          </>
        }
      />
      <RoleUse
        role={role}
        roles={roles}
        draft={draft}
        problems={problems}
        onChange={(next) => {
          forget();
          setDraft(next);
        }}
      />
      <RoleMembers campus={campus} role={role} first={members} />
      <TextField
        label={t("admin.roles.search")}
        type="search"
        width="medium"
        value={query}
        onChange={(event) => setQuery(event.target.value)}
        startAdornment={
          <InputAdornment position="start">
            <Icon name="search" size="small" />
          </InputAdornment>
        }
      />
      {groups.map(([module, items]) => (
        <SectionCard key={module} title={componentName(t, module)}>
          {items.map((permission) => {
            const value = valueIn(role, draft, permission.code);
            const kept = role.protected.includes(permission.code);
            const risks = permission.risks.map((r) => t(`access.risk.${r}`)).join(", ");
            return (
              <Box
                key={permission.code}
                sx={{
                  display: "flex",
                  alignItems: "center",
                  gap: 2,
                  flexWrap: "wrap",
                  py: 1.25,
                  "& + &": { borderTop: 1, borderColor: "divider" },
                  bgcolor: value !== valueIn(role, UNTOUCHED, permission.code) ? "color-mix(in srgb, var(--k-palette-warning-main) 8%, transparent)" : "transparent",
                  mx: -1,
                  px: 1,
                  borderRadius: "var(--k-shape-small)",
                }}
              >
                <Stack direction="row" spacing={1} sx={{ flex: 1, minInlineSize: 220, alignItems: "center" }}>
                  <Tooltip title={permission.code}>
                    <Typography variant="body2" sx={{ fontWeight: 500 }}>
                      {permissionName(t, permission.code)}
                    </Typography>
                  </Tooltip>
                  {risks ? (
                    <Tooltip title={t("admin.roles.risk", { risks })}>
                      <Box component="span" role="img" tabIndex={0} aria-label={t("admin.roles.risk", { risks })} sx={{ display: "flex", color: "warning.main" }}>
                        <Icon name="warning" size="small" />
                      </Box>
                    </Tooltip>
                  ) : null}
                </Stack>
                {kept ? (
                  <Stack direction="row" spacing={0.75} sx={{ alignItems: "center", color: "text.secondary" }}>
                    <Icon name="lock" size="small" />
                    <Typography variant="body2">{t("admin.roles.protected")}</Typography>
                  </Stack>
                ) : (
                  <ToggleButtonGroup
                    exclusive
                    size="small"
                    value={value}
                    aria-label={permissionName(t, permission.code)}
                    onChange={(_, next: Choice | null) => next && choose(permission.code, next)}
                    sx={{ "& .MuiToggleButton-root": { textTransform: "none", gap: 0.5, px: 1.25, fontWeight: 600 } }}
                  >
                    {CHOICES.map((choice) => (
                      <ToggleButton key={choice} value={choice} sx={{ "&.Mui-selected": { color: LOOK[choice].color, bgcolor: LOOK[choice].bg } }}>
                        <Icon name={LOOK[choice].icon} size="small" />
                        {valueName(t, choice)}
                      </ToggleButton>
                    ))}
                  </ToggleButtonGroup>
                )}
              </Box>
            );
          })}
        </SectionCard>
      ))}
      <ChangesBar
        open={count > 0}
        label={roleName(t, role)}
        message={t("admin.changes", { n: count })}
        saveLabel={t("admin.roles.save")}
        discardLabel={t("changes.discard")}
        busy={busy}
        onSave={() => void save()}
        onDiscard={() => setDraft(UNTOUCHED)}
      />
      {guard}
    </Stack>
  );
}
