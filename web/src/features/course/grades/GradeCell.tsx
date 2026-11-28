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
 * One grade of the grader report: shown as it counts, written in place (Enter keeps it, Escape leaves it), and with a
 * menu to override it, lock it, hide it, leave it out of the totals or read its history.
 */

import Box from "@mui/material/Box";
import IconButton from "@mui/material/IconButton";
import InputBase from "@mui/material/InputBase";
import ListItemIcon from "@mui/material/ListItemIcon";
import Menu from "@mui/material/Menu";
import MenuItem from "@mui/material/MenuItem";
import Tooltip from "@mui/material/Tooltip";
import { useState } from "react";

import { Icon } from "@kampus/ui";

import { useI18n } from "../../../i18n/I18nProvider";
import type { GradeView, RecordView } from "./types";

/** What a cell asks its report to do. */
export interface CellActions {
  readonly onSet: (raw: string | null) => Promise<boolean>;
  readonly onOverride: () => void;
  readonly onToggle: (what: "lock" | "hidden" | "excluded", on: boolean) => void;
  readonly onHistory: () => void;
}

/** `<GradeCell record={record} grade={grade} name="Ada" {...actions} />` */
export function GradeCell({ record, grade, name, onSet, onOverride, onToggle, onHistory }: { readonly record: RecordView; readonly grade: GradeView | undefined; readonly name: string } & CellActions) {
  const { t, number } = useI18n();
  const [editing, setEditing] = useState(false);
  const [value, setValue] = useState("");
  const [menu, setMenu] = useState<HTMLElement | null>(null);
  const computed = record.kind === "category_total" || record.kind === "course_total";
  const locked = Boolean(grade?.locked_at) || Boolean(record.locked_at);
  const shown = grade?.text ?? (grade?.final !== null && grade?.final !== undefined ? number(grade.final) : "–");
  const label = t("grades.cell", { name, record: record.title });

  async function keep() {
    const raw = value.trim() === "" ? null : value.trim().replace(",", ".");
    if (await onSet(raw)) setEditing(false);
  }

  if (editing) {
    return (
      <InputBase
        autoFocus
        value={value}
        inputProps={{ "aria-label": label, inputMode: "decimal" }}
        onChange={(event) => setValue(event.target.value)}
        onKeyDown={(event) => {
          if (event.key === "Enter") void keep();
          if (event.key === "Escape") setEditing(false);
        }}
        onBlur={() => setEditing(false)}
        sx={{ inlineSize: 72, px: 0.75, border: 1, borderColor: "primary.main", borderRadius: 1, typography: "body2" }}
      />
    );
  }

  return (
    <Box sx={{ display: "flex", alignItems: "center", justifyContent: "flex-end", gap: 0.25 }}>
      <Box
        component={computed || locked ? "span" : "button"}
        type={computed || locked ? undefined : "button"}
        aria-label={computed || locked ? undefined : t("grades.cell.edit", { name, record: record.title })}
        onClick={
          computed || locked
            ? undefined
            : () => {
                setValue(grade?.raw ?? "");
                setEditing(true);
              }
        }
        sx={{ all: "unset", cursor: computed || locked ? "default" : "text", px: 0.75, py: 0.25, borderRadius: 1, fontWeight: computed ? 700 : 400, color: grade?.excluded ? "text.disabled" : "inherit", textDecoration: grade?.excluded ? "line-through" : "none", "&:hover": computed || locked ? undefined : { bgcolor: "action.hover" }, "&:focus-visible": { outline: 2, outlineColor: "primary.main", outlineStyle: "solid" } }}
      >
        {shown}
      </Box>
      {grade?.overridden ? (
        <Tooltip title={t("grades.overridden")}>
          <span>
            <Icon name="edit_note" size="small" sx={{ color: "warning.main" }} />
          </span>
        </Tooltip>
      ) : null}
      {locked ? <Icon name="lock" size="small" sx={{ color: "text.secondary" }} /> : null}
      {grade?.hidden_until ? <Icon name="visibility_off" size="small" sx={{ color: "text.secondary" }} /> : null}
      {grade ? (
        <IconButton size="small" aria-label={t("grades.cell.more", { name, record: record.title })} aria-haspopup="menu" onClick={(event) => setMenu(event.currentTarget)} sx={{ opacity: 0.6, "&:hover, &:focus-visible": { opacity: 1 } }}>
          <Icon name="more_vert" size="small" />
        </IconButton>
      ) : null}
      <Menu anchorEl={menu} open={menu !== null} onClose={() => setMenu(null)}>
        {computed ? null : (
          <MenuItem
            onClick={() => {
              setMenu(null);
              onOverride();
            }}
          >
            <ListItemIcon>
              <Icon name="edit_note" size="small" />
            </ListItemIcon>
            {grade?.overridden ? t("grades.override.change") : t("grades.override")}
          </MenuItem>
        )}
        <MenuItem
          onClick={() => {
            setMenu(null);
            onToggle("lock", !grade?.locked_at);
          }}
        >
          <ListItemIcon>
            <Icon name={grade?.locked_at ? "lock_open" : "lock"} size="small" />
          </ListItemIcon>
          {grade?.locked_at ? t("grades.unlock") : t("grades.lock")}
        </MenuItem>
        <MenuItem
          onClick={() => {
            setMenu(null);
            onToggle("hidden", !grade?.hidden_until);
          }}
        >
          <ListItemIcon>
            <Icon name={grade?.hidden_until ? "visibility" : "visibility_off"} size="small" />
          </ListItemIcon>
          {grade?.hidden_until ? t("grades.show") : t("grades.hide")}
        </MenuItem>
        <MenuItem
          onClick={() => {
            setMenu(null);
            onToggle("excluded", !grade?.excluded);
          }}
        >
          <ListItemIcon>
            <Icon name={grade?.excluded ? "add_circle" : "do_not_disturb_on"} size="small" />
          </ListItemIcon>
          {grade?.excluded ? t("grades.include") : t("grades.exclude")}
        </MenuItem>
        <MenuItem
          onClick={() => {
            setMenu(null);
            onHistory();
          }}
        >
          <ListItemIcon>
            <Icon name="history" size="small" />
          </ListItemIcon>
          {t("grades.history")}
        </MenuItem>
      </Menu>
    </Box>
  );
}
