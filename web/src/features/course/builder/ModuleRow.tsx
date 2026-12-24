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
 * A course module in the content of a course being edited: dragged to another place or section, renamed where it is
 * read, and with everything else that may be done with it in its menu.
 */

import Box from "@mui/material/Box";
import MuiLink from "@mui/material/Link";
import Stack from "@mui/material/Stack";
import Typography from "@mui/material/Typography";
import Link from "next/link";
import { useState } from "react";

import { Icon, StatusBadge } from "@kampus/ui";

import type { CourseModule } from "../../../api/types";
import { activityHref } from "../../../host/activity";
import { Content } from "../../editor/Content";
import { inlineText } from "../inline";
import { useI18n } from "../../../i18n/I18nProvider";
import { ItemMenu } from "../../shell/ItemMenu";
import { RenameInPlace } from "../../shell/RenameInPlace";
import { type ModuleType, typeIcon, typeName } from "./types";

/** The kind of what a module row carries when dragged. */
export const DRAGGED_MODULE = "application/x-kampus-module";

/** What may be done with a course module. */
export interface ModuleActions {
  readonly onRename: (title: string) => Promise<boolean>;
  readonly onEdit: () => void;
  /** Opens who may open it. */
  readonly onAccess: () => void;
  readonly onShow: (shown: boolean) => void;
  readonly onCopy: () => void;
  /** Takes away what people did in it. */
  readonly onReset: () => void;
  readonly onDelete: () => void;
  readonly onUp?: () => void;
  readonly onDown?: () => void;
  /** Chooses another section for it; none when the course has one section. */
  readonly onMove?: () => void;
  /** The page of its permissions, for whoever may change them. */
  readonly permissions?: string;
  /** Something dragged was dropped on the row, to go before it. */
  readonly onDropBefore: (module: string) => void;
}

/** The props of `ModuleRow`. */
export interface ModuleRowProps extends ModuleActions {
  readonly course: string;
  readonly module: CourseModule;
  readonly type: ModuleType | undefined;
  readonly busy: boolean;
}

/** `<ModuleRow course={id} module={module} type={type} busy={busy} {...actions} />` */
export function ModuleRow({ course, module, type, busy, onRename, onEdit, onAccess, onShow, onCopy, onReset, onDelete, onUp, onDown, onMove, permissions, onDropBefore }: ModuleRowProps) {
  const { t } = useI18n();
  const [over, setOver] = useState(false);
  // While its name is written the row is not dragged, so the pointer selects the text.
  const [writing, setWriting] = useState(false);
  const hidden = module.visibility.mode === "hidden";
  const name = module.title;
  const text = inlineText(type, module);
  return (
    <Box
      component="li"
      draggable={!writing}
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
      sx={{ display: "flex", alignItems: text ? "flex-start" : "center", gap: 1.5, px: 1.5, py: 1, borderRadius: "var(--k-shape-borderRadius)", border: 1, borderColor: "divider", bgcolor: "background.paper", boxShadow: over ? "inset 0 3px 0 0 var(--k-palette-primary-main)" : "none" }}
    >
      <Icon name="drag_indicator" size="small" sx={{ color: "text.secondary", cursor: "grab" }} />
      <Icon name={typeIcon(type)} size="small" sx={{ color: hidden ? "text.secondary" : undefined }} />
      <Box sx={{ flex: 1, minInlineSize: 0, display: "flex", flexWrap: "wrap", alignItems: "center", columnGap: 1.5, rowGap: 0.5 }}>
        <Stack sx={{ flex: "1 1 9rem", minInlineSize: 0 }}>
          <Typography component="div" variant="subtitle1" color={hidden ? "text.secondary" : undefined}>
            <RenameInPlace name={name} label={t("builder.rename", { name })} onRename={onRename} onWriting={setWriting} disabled={busy}>
              {(shown) =>
                text === null ? (
                  <MuiLink component={Link} href={activityHref(course, module.id)} color="inherit" underline="hover" draggable={false}>
                    {shown}
                  </MuiLink>
                ) : (
                  shown
                )
              }
            </RenameInPlace>
          </Typography>
          <Typography variant="caption" color="text.secondary">
            {typeName(t, type)}
          </Typography>
          {text ? <Content html={text} sx={{ mt: 1, maxInlineSize: "75ch", overflowWrap: "anywhere" }} /> : null}
        </Stack>
        {hidden ? <StatusBadge label={t("builder.hidden")} tone="neutral" /> : null}
        {!module.on_course_page ? <StatusBadge label={t("builder.unlisted")} tone="neutral" /> : null}
      </Box>
      <ItemMenu
        label={t("builder.actions.of", { name })}
        disabled={busy}
        actions={[
          { label: t("builder.settings"), icon: "settings", onSelect: onEdit },
          { label: t("builder.access"), icon: "lock", onSelect: onAccess },
          { label: t(hidden ? "builder.show" : "builder.hide"), icon: hidden ? "visibility" : "visibility_off", onSelect: () => onShow(hidden) },
          onUp && { label: t("builder.up"), icon: "arrow_upward", onSelect: onUp },
          onDown && { label: t("builder.down"), icon: "arrow_downward", onSelect: onDown },
          onMove && { label: t("builder.move"), icon: "drive_file_move", onSelect: onMove },
          Boolean(type?.features.includes("copy")) && { label: t("builder.copy"), icon: "content_copy", onSelect: onCopy },
          text === null && { label: t("builder.reset"), icon: "restart_alt", onSelect: onReset },
          permissions !== undefined && { label: t("builder.permissions"), icon: "shield_person", href: permissions },
          { label: t("builder.delete"), icon: "delete", onSelect: onDelete, danger: true },
        ]}
      />
    </Box>
  );
}
