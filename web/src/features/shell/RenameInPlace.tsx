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
 * A name written where it is read: a pencil after it turns it into a field. Enter or leaving the field saves it, and
 * Escape leaves it as it was.
 */

import IconButton from "@mui/material/IconButton";
import InputBase from "@mui/material/InputBase";
import Stack from "@mui/material/Stack";
import Tooltip from "@mui/material/Tooltip";
import { useEffect, useRef, useState, type ReactNode } from "react";

import { Icon } from "@kampus/ui";

/** The props of `RenameInPlace`. */
export interface RenameInPlaceProps {
  /** The name now. */
  readonly name: string;
  /** What the pencil and the field say, such as "Rename Unit 1". */
  readonly label: string;
  /** Saves the new name; the field stays open when it answers false. */
  readonly onRename: (name: string) => Promise<boolean>;
  /** Told when the field opens and closes. */
  readonly onWriting?: (writing: boolean) => void;
  readonly disabled?: boolean;
  /** How the name is read; the name itself when it is not given. */
  readonly children?: (name: string) => ReactNode;
}

/** `<RenameInPlace name={module.title} label={…} onRename={save}>{(name) => <Link …>{name}</Link>}</RenameInPlace>` */
export function RenameInPlace({ name, label, onRename, onWriting, disabled = false, children }: RenameInPlaceProps) {
  const [draft, setDraft] = useState<string | null>(null);
  /** The name just saved, read until the page gives it back. */
  const [saved, setSaved] = useState<{ readonly over: string; readonly name: string } | null>(null);
  const shown = saved?.over === name ? saved.name : name;
  const pencil = useRef<HTMLButtonElement>(null);
  /** Whether the field closed with the keyboard, so the focus goes back to the pencil. */
  const returning = useRef(false);
  /** Whether the name is on its way, so leaving the field does not send it twice. */
  const sending = useRef(false);
  const writing = draft !== null;
  const told = useRef(onWriting);
  told.current = onWriting;
  useEffect(() => {
    told.current?.(writing);
    if (!writing && returning.current) pencil.current?.focus();
    returning.current = false;
  }, [writing]);

  const save = async () => {
    const next = draft?.trim() ?? "";
    if (sending.current) return;
    if (!next || next === shown) {
      setDraft(null);
      return;
    }
    sending.current = true;
    const done = await onRename(next);
    sending.current = false;
    if (!done) return;
    setSaved({ over: name, name: next });
    setDraft(null);
  };

  if (writing) {
    return (
      <InputBase
        autoFocus
        fullWidth
        value={draft}
        onChange={(event) => setDraft(event.target.value)}
        onFocus={(event) => event.target.select()}
        onBlur={() => void save()}
        onKeyDown={(event) => {
          if (event.key !== "Enter" && event.key !== "Escape") return;
          event.preventDefault();
          event.stopPropagation();
          returning.current = true;
          if (event.key === "Enter") void save();
          else setDraft(null);
        }}
        slotProps={{ input: { "aria-label": label } }}
        sx={{ font: "inherit", letterSpacing: "inherit", color: "inherit", borderRadius: "var(--k-shape-borderRadius)", outline: "2px solid var(--k-palette-primary-main)", outlineOffset: 2, "& input": { p: 0, font: "inherit", blockSize: "auto" } }}
      />
    );
  }
  return (
    <Stack component="span" direction="row" spacing={0.5} sx={{ alignItems: "center", minInlineSize: 0 }}>
      <span style={{ minInlineSize: 0, overflowWrap: "anywhere" }}>{children ? children(shown) : shown}</span>
      <Tooltip title={label}>
        <span>
          <IconButton ref={pencil} size="small" aria-label={label} disabled={disabled} onClick={() => setDraft(shown)}>
            <Icon name="edit" size="small" />
          </IconButton>
        </span>
      </Tooltip>
    </Stack>
  );
}
