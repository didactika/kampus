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
 * A course module in the editor of a course: dragged to another place or section, moved up or down from the keyboard,
 * shown or hidden, edited, copied, given its own permissions, or put in the recycle bin.
 */

import Box from "@mui/material/Box";
import IconButton from "@mui/material/IconButton";
import Stack from "@mui/material/Stack";
import Tooltip from "@mui/material/Tooltip";
import Typography from "@mui/material/Typography";
import Link from "next/link";
import { useState } from "react";

import { Icon, StatusBadge } from "@kampus/ui";

import type { CourseModule } from "../../../api/types";
import { useI18n } from "../../../i18n/I18nProvider";
import { type ModuleType, typeIcon, typeName } from "./types";

/** The kind of what a module row carries when dragged. */
export const DRAGGED_MODULE = "application/x-kampus-module";

/** What a row may do. */
export interface ModuleActions {
  readonly onEdit: () => void;
  readonly onCopy: () => void;
  readonly onDelete: () => void;
  readonly onUp?: () => void;
  readonly onDown?: () => void;
  /** The page of its permissions, for whoever may change them. */
  readonly permissions?: string;
  /** Something dragged was dropped on the row, to go before it. */
  readonly onDropBefore: (module: string) => void;
}

/** `<ModuleRow module={module} type={type} busy={busy} {...actions} />` */
export function ModuleRow({ module, type, busy, onEdit, onCopy, onDelete, onUp, onDown, permissions, onDropBefore }: { readonly module: CourseModule; readonly type: ModuleType | undefined; readonly busy: boolean } & ModuleActions) {
  const { t } = useI18n();
  const [over, setOver] = useState(false);
  const hidden = module.visibility.mode === "hidden";
  const action = (label: string, icon: string, run: (() => void) | undefined) =>
    run ? (
      <Tooltip title={label}>
        <span>
          <IconButton size="small" aria-label={`${label}: ${module.title}`} disabled={busy} onClick={run}>
            <Icon name={icon} size="small" />
          </IconButton>
        </span>
      </Tooltip>
    ) : null;
  return (
    <Box
      component="li"
      draggable
      onDragStart={(event) => {
        event.dataTransfer.setData(DRAGGED_MODULE, module.id);
        event.dataTransfer.effectAllowed = "move";
      }}
      onDragOver={(event) => {
        if (![...event.dataTransfer.types].includes(DRAGGED_MODULE)) return;
        event.preventDefault();
        event.stopPropagation();
        setOver(true);
      }}
      onDragLeave={() => setOver(false)}
      onDrop={(event) => {
        event.preventDefault();
        event.stopPropagation();
        setOver(false);
        const dragged = event.dataTransfer.getData(DRAGGED_MODULE);
        if (dragged && dragged !== module.id) onDropBefore(dragged);
      }}
      sx={{ display: "flex", flexWrap: { xs: "wrap", sm: "nowrap" }, alignItems: "center", gap: 1.5, px: 1.5, py: 1, borderRadius: "var(--k-shape-borderRadius)", border: 1, borderColor: "divider", bgcolor: "background.paper", boxShadow: over ? "inset 0 3px 0 0 var(--k-palette-primary-main)" : "none", opacity: hidden ? 0.7 : 1 }}
    >
      <Icon name="drag_indicator" size="small" sx={{ color: "text.secondary", cursor: "grab" }} />
      <Icon name={typeIcon(type)} size="small" />
      <Stack sx={{ flex: 1, minInlineSize: { xs: "60%", sm: 0 } }}>
        <Typography variant="body2" noWrap sx={{ fontWeight: 600 }}>
          {module.title}
        </Typography>
        <Typography variant="caption" color="text.secondary">
          {typeName(t, type)}
        </Typography>
      </Stack>
      {hidden ? <StatusBadge label={t("builder.hidden")} tone="neutral" /> : null}
      {!module.on_course_page ? <StatusBadge label={t("builder.unlisted")} tone="neutral" /> : null}
      <Stack direction="row" sx={{ flexShrink: 0, marginInlineStart: "auto" }}>
        {action(t("builder.up"), "arrow_upward", onUp)}
        {action(t("builder.down"), "arrow_downward", onDown)}
        {action(t("builder.edit"), "edit", onEdit)}
        {type?.features.includes("copy") ? action(t("builder.copy"), "content_copy", onCopy) : null}
        {permissions ? (
          <Tooltip title={t("builder.permissions")}>
            <IconButton component={Link} href={permissions} size="small" aria-label={`${t("builder.permissions")}: ${module.title}`}>
              <Icon name="shield_person" size="small" />
            </IconButton>
          </Tooltip>
        ) : null}
        {action(t("builder.delete"), "delete", onDelete)}
      </Stack>
    </Box>
  );
}
