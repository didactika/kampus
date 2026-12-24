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
 * The frame of a widget on a page being arranged. The widget shows exactly as it reads, with nothing added around it:
 * an outline marks it under the pointer or when selected, and a small bar floating over its corner names it and holds
 * its actions (pin, settings, remove). The whole widget is what the person drags; its content is a preview that
 * cannot be used, except for its texts, which are edited where they are. A widget with an editor of its own is used
 * as it is, and dragged by its name.
 */

import Box from "@mui/material/Box";
import IconButton from "@mui/material/IconButton";
import Stack from "@mui/material/Stack";
import Tooltip from "@mui/material/Tooltip";
import Typography from "@mui/material/Typography";
import { forwardRef, type HTMLAttributes, type PointerEvent, type ReactNode, type Ref } from "react";

import { Icon } from "@kampus/ui";

import { useI18n } from "../../i18n/I18nProvider";
import { EditInPlaceProvider, type EditInPlaceValue } from "../editor/EditInPlace";

/** The props of `WidgetFrame`. */
export interface WidgetFrameProps extends HTMLAttributes<HTMLDivElement> {
  /** The name of the widget, in the language of the page. */
  readonly name: string;
  /** Its icon. */
  readonly icon: string;
  /** Whether it is the one selected. */
  readonly selected?: boolean;
  /** Whether it is following the pointer. */
  readonly lifted?: boolean;
  /** Whether it keeps one size, which the frame says. */
  readonly fixed?: boolean;
  /** Whether it is pinned where it is, rather than rising to the widgets above it. */
  readonly pinned?: boolean;
  /** Pins it, or lets it rise again. */
  readonly onPin?: () => void;
  /** Whether a scope above locks it here, which the frame says, with no way to change it. */
  readonly held?: boolean;
  /** Whether it is locked here for the scopes below. */
  readonly locked?: boolean;
  /** Locks it for the scopes below, or frees it. */
  readonly onLock?: () => void;
  /** Opens its settings; none when it declares no settings. */
  readonly onSettings?: () => void;
  /** Removes it from the page; none when every page holds it. */
  readonly onRemove?: () => void;
  /** Where its content is, to measure the height it shows. */
  readonly contentRef?: Ref<HTMLDivElement>;
  /** The most its content shows, in pixels: the height of its rows. */
  readonly maxContent?: number;
  /** Its settings and how to change one, for the texts it edits in place. */
  readonly edit?: EditInPlaceValue;
  /** Whether its content is used here, as an editor of its own; it is then dragged only by its name. */
  readonly live?: boolean;
  /** The pointer took it by its name, where only that drags it. */
  readonly onGrab?: (event: PointerEvent<HTMLElement>) => void;
  /** Its content, or its shape until the page is rendered again. */
  readonly children: ReactNode;
}

/** Keeps a press on a button of the frame from starting a drag of the whole frame. */
const own = {
  onPointerDown: (event: { stopPropagation: () => void }) => event.stopPropagation(),
  onKeyDown: (event: { stopPropagation: () => void }) => event.stopPropagation(),
};

/** `<WidgetFrame name="Catalogue" icon="school">{preview}</WidgetFrame>` */
export const WidgetFrame = forwardRef<HTMLDivElement, WidgetFrameProps>(function WidgetFrame(
  { name, icon, selected = false, lifted = false, fixed = false, pinned = false, onPin, held = false, locked = false, onLock, onSettings, onRemove, contentRef, maxContent, edit, live = false, onGrab, children, style, ...rest },
  ref,
) {
  const { t } = useI18n();
  const action = (label: string, glyph: string, onClick: () => void, extra: object = {}) => (
    <Tooltip title={label}>
      <IconButton size="small" aria-label={label} {...own} {...extra} onClick={(event) => (event.stopPropagation(), onClick())}>
        <Icon name={glyph} size="small" />
      </IconButton>
    </Tooltip>
  );
  return (
    <Box
      ref={ref}
      style={style}
      {...rest}
      sx={{
        position: "relative",
        blockSize: "100%",
        borderRadius: "var(--k-shape-large)",
        cursor: live ? "auto" : held ? "not-allowed" : "move",
        touchAction: live ? "auto" : "none",
        userSelect: live ? "auto" : "none",
        outline: "none",
        transform: lifted ? "scale(1.01)" : undefined,
        transition: "transform 200ms cubic-bezier(0.2, 0, 0, 1)",
        // The outline is drawn on the widget itself, so it follows its own shape and the radius of its corners.
        "& .widget-content > *": {
          outline: "2px solid transparent",
          outlineOffset: -2,
          transition: "outline-color 120ms, box-shadow 200ms cubic-bezier(0.2, 0, 0, 1)",
          ...(selected || lifted ? { outlineColor: "var(--k-palette-primary-main)" } : {}),
          ...(lifted ? { boxShadow: "0 24px 48px -12px color-mix(in srgb, var(--k-palette-primary-main) 45%, transparent)" } : {}),
        },
        "&:hover .widget-content > *": selected || lifted ? {} : { outlineColor: "color-mix(in srgb, var(--k-palette-primary-main) 45%, transparent)" },
        "&:focus-visible .widget-content > *": { outlineWidth: 3, outlineColor: "var(--k-palette-primary-main)" },
        "& .widget-actions": { opacity: selected ? 1 : 0, transform: selected ? "none" : "translateY(-4px)", transition: "opacity 120ms, transform 120ms" },
        "&:hover .widget-actions, &:focus-within .widget-actions": { opacity: 1, transform: "none" },
        // While one of its texts is being written, its actions step aside so they never cover the text.
        "&:has(.editable-text:focus-within) .widget-actions": { opacity: 0, pointerEvents: "none" },
      }}
    >
      <Box ref={contentRef} className="widget-content" sx={{ pointerEvents: live ? "auto" : "none", overflow: "clip", overflowClipMargin: 40, maxBlockSize: maxContent, display: "flex", flexDirection: "column", "& > *": { minBlockSize: 0 } }}>
        <EditInPlaceProvider value={lifted ? null : (edit ?? null)}>{children}</EditInPlaceProvider>
      </Box>
      {lifted ? null : (
        <Stack
          direction="row"
          className="widget-actions"
          sx={{
            position: "absolute",
            // Over an editor it sits on its edge, off what the person uses.
            insetBlockStart: live ? -18 : 8,
            insetInlineEnd: 8,
            zIndex: 2,
            alignItems: "center",
            gap: 0.25,
            pl: 1.25,
            pr: 0.5,
            py: 0.25,
            maxInlineSize: "calc(100% - 16px)",
            borderRadius: "var(--k-shape-full)",
            bgcolor: "background.paper",
            border: 1,
            borderColor: "divider",
            boxShadow: 3,
            color: "text.primary",
          }}
        >
          <Box onPointerDown={onGrab} sx={{ display: "flex", alignItems: "center", minInlineSize: 0, ...(onGrab ? { cursor: "move", touchAction: "none", userSelect: "none" } : {}) }}>
            <Box sx={{ color: "primary.main", display: "flex", flex: "none" }} aria-hidden>
              <Icon name={icon} size="small" />
            </Box>
            <Typography variant="caption" noWrap sx={{ fontWeight: 600, mx: 0.75, minInlineSize: 0 }}>
              {name}
            </Typography>
          </Box>
          {held ? (
            <Tooltip title={t("grid.held")}>
              <Box sx={{ color: "warning.main", display: "flex", px: 0.5 }} role="img" aria-label={t("grid.held")}>
                <Icon name="lock" size="small" />
              </Box>
            </Tooltip>
          ) : null}
          {onLock ? action(t(locked ? "grid.unlock" : "grid.lock"), locked ? "lock" : "lock_open", onLock, { "aria-pressed": locked, sx: { color: locked ? "primary.main" : undefined } }) : null}
          {fixed && !held ? (
            <Tooltip title={t("grid.fixed")}>
              <Box sx={{ color: "text.secondary", display: "flex", px: 0.5 }} role="img" aria-label={t("grid.fixed")}>
                <Icon name="lock" size="small" />
              </Box>
            </Tooltip>
          ) : null}
          {onPin ? action(t(pinned ? "grid.unpin" : "grid.pin"), pinned ? "keep" : "keep_off", onPin, { "aria-pressed": pinned, sx: { color: pinned ? "primary.main" : undefined } }) : null}
          {onSettings ? action(t("dashboard.settings"), "tune", onSettings) : null}
          {onRemove ? action(t("dashboard.remove"), "delete", onRemove, { sx: { color: "error.main" } }) : null}
        </Stack>
      )}
    </Box>
  );
});
