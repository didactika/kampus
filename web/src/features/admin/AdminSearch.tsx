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
 * The search of the administration, at hand on every page of it: it finds pages by their name and settings by their
 * name, their help and their key, and leads to them. What it finds opens under it and closes with Escape, with a click
 * elsewhere, or once the person leaves it.
 */

import Box from "@mui/material/Box";
import InputAdornment from "@mui/material/InputAdornment";
import OutlinedInput from "@mui/material/OutlinedInput";
import { lazy, Suspense, useRef, useState } from "react";

import { Icon } from "@kampus/ui";

import type { ScopeSetting } from "../../api/types";
import { useI18n } from "../../i18n/I18nProvider";
import type { AdminTab } from "./sections";

/** Brings what a search finds, so the pages of the administration do not carry it. */
const bring = () => import("./AdminFound");

/** What a search finds, brought when the person goes to the field. */
const AdminFound = lazy(() => bring().then((module) => ({ default: module.AdminFound })));

/** The props of `AdminSearch`. */
export interface AdminSearchProps {
  readonly map: readonly AdminTab[];
  /** The settings the person may change. */
  readonly settings: readonly ScopeSetting[];
}

/** `<AdminSearch map={map} settings={settings} />` */
export function AdminSearch({ map, settings }: AdminSearchProps) {
  const { t } = useI18n();
  const [query, setQuery] = useState("");
  const [open, setOpen] = useState(false);
  const field = useRef<HTMLInputElement>(null);
  const leave = () => {
    setOpen(false);
    setQuery("");
  };
  return (
    <Box
      role="search"
      onBlur={(event) => {
        if (!event.currentTarget.contains(event.relatedTarget)) setOpen(false);
      }}
      onKeyDown={(event) => {
        if (event.key !== "Escape" || !open) return;
        event.preventDefault();
        setOpen(false);
        field.current?.focus();
      }}
      sx={{ position: "relative", inlineSize: { xs: "100%", sm: 340 } }}
    >
      <OutlinedInput
        fullWidth
        type="search"
        placeholder={t("admin.search.all")}
        value={query}
        onChange={(event) => {
          setQuery(event.target.value);
          setOpen(true);
        }}
        onFocus={() => {
          void bring();
          setOpen(true);
        }}
        onClick={() => setOpen(true)}
        inputRef={field}
        inputProps={{ "aria-label": t("admin.search.all") }}
        startAdornment={
          <InputAdornment position="start">
            <Icon name="search" size="small" />
          </InputAdornment>
        }
        sx={{ borderRadius: "var(--k-shape-full)", pl: 1.5, "& input": { pl: 0.5 } }}
      />
      {open && query.trim() ? (
        <Suspense fallback={null}>
          <AdminFound map={map} settings={settings} query={query} onChosen={leave} />
        </Suspense>
      ) : null}
    </Box>
  );
}
