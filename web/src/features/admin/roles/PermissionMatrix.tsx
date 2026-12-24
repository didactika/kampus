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
 * The matrix of permissions of a campus: a row per permission, grouped by the module that declares it, and a column
 * per role, each cell the value the role gives it. A cell opens one menu shared by the whole matrix, and a value
 * chosen is saved at once. The header of a role says whether it asks for a second factor and changes it.
 */

import Box from "@mui/material/Box";
import ButtonBase from "@mui/material/ButtonBase";
import IconButton from "@mui/material/IconButton";
import InputAdornment from "@mui/material/InputAdornment";
import ListItemIcon from "@mui/material/ListItemIcon";
import Menu from "@mui/material/Menu";
import MenuItem from "@mui/material/MenuItem";
import Stack from "@mui/material/Stack";
import Tooltip from "@mui/material/Tooltip";
import Typography from "@mui/material/Typography";
import Link from "next/link";
import { useMemo, useState } from "react";

import { Icon, ScrollRegion, TextField } from "@kampus/ui";

import { browserApi, versioned } from "../../../api/browser";
import type { PermissionInfo, RoleView } from "../../../api/types";
import { useI18n } from "../../../i18n/I18nProvider";
import { componentName } from "../../../i18n/names";
import { useAction } from "../../shell/useAction";
import { CHOICES, type Choice, LOOK, permissionName, roleName, valueName } from "./words";

/** The cell a menu is open for. */
interface Open {
  readonly anchor: HTMLElement;
  readonly role: RoleView;
  readonly permission: string;
}

/** The props of `PermissionMatrix`. */
export interface PermissionMatrixProps {
  readonly roles: readonly RoleView[];
  readonly permissions: readonly PermissionInfo[];
}

/** `<PermissionMatrix roles={roles} permissions={permissions} />` */
export function PermissionMatrix({ roles: initial, permissions }: PermissionMatrixProps) {
  const { t } = useI18n();
  const { busy, run } = useAction({ stale: t("admin.roles.conflict") });
  // What the API answered of each role changed here, until the page is read again and brings a later one.
  const [changed, setChanged] = useState<Readonly<Record<string, RoleView>>>({});
  const roles = initial.map((role) => {
    const later = changed[role.id];
    return later && later.version > role.version ? later : role;
  });
  const [query, setQuery] = useState("");
  const [open, setOpen] = useState<Open | null>(null);

  const groups = useMemo(() => {
    const words = query.trim().toLowerCase();
    const byModule = new Map<string, PermissionInfo[]>();
    for (const permission of permissions) {
      if (words && !`${permission.code} ${permissionName(t, permission.code)} ${componentName(t, permission.module)}`.toLowerCase().includes(words)) continue;
      byModule.set(permission.module, [...(byModule.get(permission.module) ?? []), permission]);
    }
    return [...byModule.entries()];
  }, [permissions, query, t]);

  const replace = (role: RoleView) => setChanged((current) => ({ ...current, [role.id]: role }));

  function choose(value: Choice) {
    if (!open) return;
    const { role, permission } = open;
    setOpen(null);
    void run(async () => replace(await browserApi<RoleView>(`/access/roles/${role.id}/permissions/${encodeURIComponent(permission)}`, { method: "PUT", headers: versioned(role.version), body: { value: value === "none" ? null : value } })), { done: t("admin.roles.saved") });
  }

  const factor = (role: RoleView) =>
    run(async () => replace(await browserApi<RoleView>(`/access/roles/${role.id}/second-factor`, { method: "PUT", headers: versioned(role.version), body: { required: !role.second_factor_required } })), { done: t("admin.roles.saved") });

  const sticky = { position: "sticky", insetInlineStart: 0, zIndex: 1, bgcolor: "background.paper" } as const;
  const current: Choice = open ? ((open.role.values[open.permission] as Choice | undefined) ?? "none") : "none";
  return (
    <Stack spacing={2.5}>
      <TextField
        label={t("admin.roles.search")}
        type="search"
        value={query}
        onChange={(event) => setQuery(event.target.value)}
        startAdornment={
          <InputAdornment position="start">
            <Icon name="search" size="small" />
          </InputAdornment>
        }
        width="medium"
      />
      <ScrollRegion framed tall label={t("admin.page.roles")}>
        <Box component="table" sx={{ borderCollapse: "separate", borderSpacing: 0, minInlineSize: "100%", "& th, & td": { borderBottom: 1, borderColor: "divider" } }}>
          <Box component="thead" sx={{ position: "sticky", top: 0, zIndex: 2, bgcolor: "background.paper" }}>
            <tr>
              <Box component="th" scope="col" sx={{ ...sticky, zIndex: 3, textAlign: "start", px: 2, py: 1.5, minInlineSize: 240 }}>
                <Typography variant="caption" color="text.secondary">
                  {t("admin.explain.permission")}
                </Typography>
              </Box>
              {roles.map((role) => (
                <Box component="th" scope="col" key={role.id} sx={{ px: 1, py: 1.5, minInlineSize: 112, verticalAlign: "bottom" }}>
                  <Stack spacing={0.5} sx={{ alignItems: "center" }}>
                    <Typography
                      component={Link}
                      href={`/admin/roles/${role.id}`}
                      variant="caption"
                      sx={{ display: "inline-flex", alignItems: "center", justifyContent: "center", minBlockSize: 32, minInlineSize: 44, px: 0.5, borderRadius: "var(--k-shape-small)", fontWeight: 700, textAlign: "center", lineHeight: 1.25, color: "text.primary", textDecoration: "none", "&:hover": { textDecoration: "underline", color: "primary.main" } }}
                    >
                      {roleName(t, role)}
                    </Typography>
                    <Tooltip title={role.second_factor_required ? t("admin.roles.factor.off") : t("admin.roles.factor.on")}>
                      <IconButton
                        size="small"
                        aria-label={`${roleName(t, role)}: ${t("admin.roles.factor")}`}
                        aria-pressed={role.second_factor_required}
                        disabled={busy}
                        color={role.second_factor_required ? "primary" : "default"}
                        onClick={() => void factor(role)}
                      >
                        <Icon name={role.second_factor_required ? "mobile_lock_portrait" : "passkey"} size="small" />
                      </IconButton>
                    </Tooltip>
                  </Stack>
                </Box>
              ))}
            </tr>
          </Box>
          <tbody>
            {groups.map(([module, items]) => [
              <tr key={module}>
                <Box component="th" scope="colgroup" colSpan={roles.length + 1} sx={{ ...sticky, textAlign: "start", px: 2, pt: 2, pb: 1, bgcolor: "action.hover" }}>
                  <Typography variant="subtitle2">{componentName(t, module)}</Typography>
                </Box>
              </tr>,
              ...items.map((permission) => (
                <tr key={permission.code}>
                  <Box component="th" scope="row" sx={{ ...sticky, textAlign: "start", px: 2, py: 1, fontWeight: 400 }}>
                    <Stack direction="row" spacing={1} sx={{ alignItems: "center" }}>
                      <Typography variant="body2" title={permission.code}>
                        {permissionName(t, permission.code)}
                      </Typography>
                      {permission.risks.length ? (
                        <Tooltip title={t("admin.roles.risk", { risks: permission.risks.map((r) => t(`access.risk.${r}`)).join(", ") })}>
                          <Box component="span" role="img" sx={{ display: "flex", color: "warning.main" }} tabIndex={0} aria-label={t("admin.roles.risk", { risks: permission.risks.map((r) => t(`access.risk.${r}`)).join(", ") })}>
                            <Icon name="warning" size="small" />
                          </Box>
                        </Tooltip>
                      ) : null}
                    </Stack>
                  </Box>
                  {roles.map((role) => {
                    const value = (role.values[permission.code] as Choice | undefined) ?? "none";
                    const look = LOOK[value];
                    const kept = role.protected.includes(permission.code);
                    const label = t("admin.roles.cell", { role: roleName(t, role), permission: permission.code, value: valueName(t, value) });
                    return (
                      <Box component="td" key={role.id} sx={{ textAlign: "center", px: 0.5, py: 0.5 }}>
                        {kept ? (
                          <Tooltip title={t("admin.roles.protected")}>
                            <Box component="span" role="img" tabIndex={0} aria-label={`${label}. ${t("admin.roles.protected")}`} sx={{ display: "inline-flex", alignItems: "center", justifyContent: "center", gap: 0.25, inlineSize: 36, blockSize: 32, borderRadius: "var(--k-shape-borderRadius)", color: look.color, bgcolor: value === "none" ? "transparent" : look.bg }}>
                              <Icon name="lock" size="small" />
                            </Box>
                          </Tooltip>
                        ) : (
                          <ButtonBase
                            aria-haspopup="menu"
                            aria-label={label}
                            disabled={busy}
                            onClick={(event) => setOpen({ anchor: event.currentTarget, role, permission: permission.code })}
                            sx={{ inlineSize: 36, blockSize: 32, borderRadius: "var(--k-shape-borderRadius)", color: look.color, bgcolor: value === "none" ? "transparent" : look.bg, "&:hover, &:focus-visible": { outline: 2, outlineColor: "primary.main" } }}
                          >
                            <Icon name={look.icon} size="small" />
                          </ButtonBase>
                        )}
                      </Box>
                    );
                  })}
                </tr>
              )),
            ])}
          </tbody>
        </Box>
      </ScrollRegion>
      <Menu anchorEl={open?.anchor} open={Boolean(open)} onClose={() => setOpen(null)}>
        {CHOICES.map((choice) => (
          <MenuItem key={choice} selected={choice === current} onClick={() => choose(choice)}>
            <ListItemIcon sx={{ color: LOOK[choice].color }}>
              <Icon name={LOOK[choice].icon} size="small" />
            </ListItemIcon>
            {valueName(t, choice)}
          </MenuItem>
        ))}
      </Menu>
    </Stack>
  );
}
