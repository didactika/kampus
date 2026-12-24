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
// @package   web/src
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

"use client";

/**
 * A section in the content of a course being edited: its name, written where it is read; its course modules, and a way
 * to add one; a handle to drag it, and a menu with everything else that may be done with it.
 */

import Box from "@mui/material/Box";
import Stack from "@mui/material/Stack";
import Typography from "@mui/material/Typography";
import type { DragEvent, ReactNode } from "react";

import { Button, Icon, IconTile, SectionCard, StatusBadge } from "@kampus/ui";

import type { Section } from "../../../api/types";
import { useI18n } from "../../../i18n/I18nProvider";
import { ItemMenu } from "../../shell/ItemMenu";
import { RenameInPlace } from "../../shell/RenameInPlace";
import { DRAGGED_MODULE } from "./ModuleRow";

/** The kind of what a section carries when dragged. */
export const DRAGGED_SECTION = "application/x-kampus-section";

/** The props of `SectionBlock`; what may be done with it is given only to whoever may do it. */
export interface SectionBlockProps {
  readonly section: Section;
  /** Its name, or what stands for it when it has none. */
  readonly name: string;
  /** Its number in the course, as whoever reads it sees. */
  readonly number: number;
  /** How many activities whoever reads it finds in it. */
  readonly count: number;
  /** How deep it is, from the top of the course. */
  readonly depth: number;
  readonly busy: boolean;
  /** Whether the person changes the sections, and not only what they hold. */
  readonly editable: boolean;
  /** Its course modules, as rows. */
  readonly children: ReactNode;
  readonly onAdd: () => void;
  readonly onRename: (title: string) => Promise<boolean>;
  readonly onEdit: () => void;
  readonly onShow: (shown: boolean) => void;
  readonly onInside: () => void;
  readonly onDelete: () => void;
  readonly onUp?: () => void;
  readonly onDown?: () => void;
  /** The page of its permissions, for whoever may change them. */
  readonly permissions?: string;
  /** Something was dropped on it: a course module, to go last in it, or another section, to go before it. */
  readonly onDropped: (dragged: { readonly module?: string; readonly section?: string }) => void;
}

/** `<SectionBlock section={section} name="Unit 1" depth={0} busy={busy} editable {...actions}>{rows}</SectionBlock>` */
export function SectionBlock({ section, name, number, count, depth, busy, editable, children, onAdd, onRename, onEdit, onShow, onInside, onDelete, onUp, onDown, permissions, onDropped }: SectionBlockProps) {
  const { t } = useI18n();
  const hidden = section.visibility.mode === "hidden";
  const takes = (event: DragEvent) => [...event.dataTransfer.types].some((type) => type === DRAGGED_MODULE || (editable && type === DRAGGED_SECTION));
  return (
    <Box
      sx={{ marginInlineStart: { xs: depth, sm: depth * 3 } }}
      onDragOver={(event) => {
        if (takes(event)) event.preventDefault();
      }}
      onDrop={(event) => {
        event.preventDefault();
        onDropped({ module: event.dataTransfer.getData(DRAGGED_MODULE) || undefined, section: event.dataTransfer.getData(DRAGGED_SECTION) || undefined });
      }}
    >
      <SectionCard
        dense
        label={name}
        // The number and the count keep the head as it is read, so nothing moves when the mode is turned on.
        leading={<IconTile text={String(number)} />}
        title={
          <>
            {editable ? (
              <RenameInPlace name={section.title ?? ""} label={t("builder.rename", { name })} onRename={onRename} disabled={busy}>
                {(shown) => shown || name}
              </RenameInPlace>
            ) : (
              name
            )}
            <Typography component="span" variant="caption" color="text.secondary" sx={{ display: "block" }}>
              {t("course.section.count", { n: count })}
            </Typography>
          </>
        }
        lead={section.summary ?? undefined}
        actions={
          <Stack direction="row" spacing={0.5} sx={{ alignItems: "center" }}>
            {hidden ? <StatusBadge label={t("builder.hidden")} tone="neutral" /> : null}
            {editable ? (
              <>
                <Box
                  component="span"
                  draggable
                  role="img"
                  aria-label={t("builder.section.drag", { name })}
                  onDragStart={(event) => {
                    event.dataTransfer.setData(DRAGGED_SECTION, section.id);
                    event.dataTransfer.effectAllowed = "move";
                  }}
                  sx={{ display: "inline-flex", cursor: "grab", color: "text.secondary", px: 0.5 }}
                >
                  <Icon name="drag_indicator" size="small" />
                </Box>
                <ItemMenu
                  label={t("builder.actions.of", { name })}
                  disabled={busy}
                  actions={[
                    { label: t("builder.settings"), icon: "settings", onSelect: onEdit },
                    { label: t(hidden ? "builder.show" : "builder.hide"), icon: hidden ? "visibility" : "visibility_off", onSelect: () => onShow(hidden) },
                    onUp && { label: t("builder.up"), icon: "arrow_upward", onSelect: onUp },
                    onDown && { label: t("builder.down"), icon: "arrow_downward", onSelect: onDown },
                    { label: t("builder.section.sub"), icon: "subdirectory_arrow_right", onSelect: onInside },
                    permissions !== undefined && { label: t("builder.permissions"), icon: "shield_person", href: permissions },
                    { label: t("builder.delete"), icon: "delete", onSelect: onDelete, danger: true },
                  ]}
                />
              </>
            ) : null}
          </Stack>
        }
      >
        <Stack spacing={1}>
          {children ?? (
            <Typography variant="body2" color="text.secondary" sx={{ p: 2, border: 1, borderStyle: "dashed", borderColor: "divider", borderRadius: "var(--k-shape-borderRadius)", textAlign: "center" }}>
              {t("builder.section.empty")}
            </Typography>
          )}
          <Box>
            <Button variant="text" size="small" icon="add" busy={busy} aria-label={`${t("builder.add")}: ${name}`} onClick={onAdd}>
              {t("builder.add")}
            </Button>
          </Box>
        </Stack>
      </SectionCard>
    </Box>
  );
}
