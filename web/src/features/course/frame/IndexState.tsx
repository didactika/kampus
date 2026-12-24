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
 * Whether the index of the courses is open: on a wide page it stays beside the content as the person left it, in every
 * course, which a cookie keeps so the server draws the page right at once; on a narrow one it opens over the page.
 */

import IconButton from "@mui/material/IconButton";
import Tooltip from "@mui/material/Tooltip";
import { createContext, useContext, useMemo, useState, type ReactNode } from "react";

import { Icon } from "@kampus/ui";

import { useI18n } from "../../../i18n/I18nProvider";
import { INDEX_COOKIE } from "./index-cookie";

/** The id of the index beside the page, which its button controls. */
export const INDEX_ID = "course-index";

interface IndexState {
  /** Whether it is beside the page, on a wide one. */
  readonly beside: boolean;
  /** Whether it is over the page, on a narrow one. */
  readonly over: boolean;
  readonly setBeside: (open: boolean) => void;
  readonly setOver: (open: boolean) => void;
}

const IndexContext = createContext<IndexState>({ beside: false, over: false, setBeside: () => undefined, setOver: () => undefined });

/** Holds whether the index is open for what is under it; `open` is how the person left it. */
export function IndexProvider({ open, children }: { readonly open: boolean; readonly children: ReactNode }) {
  const [beside, show] = useState(open);
  const [over, setOver] = useState(false);
  const value = useMemo(
    () => ({
      beside,
      over,
      setOver,
      setBeside: (next: boolean) => {
        show(next);
        document.cookie = `${INDEX_COOKIE}=${next ? "open" : "closed"}; Path=/; Max-Age=31536000; SameSite=Lax`;
      },
    }),
    [beside, over],
  );
  return <IndexContext.Provider value={value}>{children}</IndexContext.Provider>;
}

/** Whether the index is open, and how to open and close it. */
export const useIndex = () => useContext(IndexContext);

/** The button that opens and closes the index. */
export function IndexButton() {
  const { t } = useI18n();
  const { beside, over, setBeside, setOver } = useIndex();
  const button = (open: boolean, turn: () => void, display: object, controls?: string) => (
    <Tooltip title={t(open ? "course.index.close" : "course.index.open")}>
      <IconButton aria-label={t("course.index")} aria-expanded={open} aria-controls={open ? controls : undefined} onClick={turn} edge="start" size="small" sx={{ display, color: open ? "primary.main" : "text.secondary" }}>
        <Icon name="toc" />
      </IconButton>
    </Tooltip>
  );
  return (
    <>
      {button(beside, () => setBeside(!beside), { xs: "none", lg: "inline-flex" }, INDEX_ID)}
      {button(over, () => setOver(!over), { xs: "inline-flex", lg: "none" })}
    </>
  );
}
