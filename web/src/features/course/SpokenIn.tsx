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
 * A part of the page in a language of its own, such as a course given in French on a campus read in Spanish: it says so
 * to what reads the page aloud, and so does the document while it shows, for what opens over the page, such as a dialog.
 */

import Box from "@mui/material/Box";
import { useEffect, type ReactNode } from "react";

/** The props of `SpokenIn`. */
export interface SpokenInProps {
  readonly language: string;
  readonly direction: "ltr" | "rtl";
  readonly children: ReactNode;
}

/** `<SpokenIn language="fr" direction="ltr">{the page}</SpokenIn>` */
export function SpokenIn({ language, direction, children }: SpokenInProps) {
  useEffect(() => {
    const { documentElement: page } = document;
    const before = { lang: page.lang, dir: page.dir };
    Object.assign(page, { lang: language, dir: direction });
    return () => void Object.assign(page, before);
  }, [language, direction]);
  return (
    <Box lang={language} dir={direction} sx={{ display: "contents" }}>
      {children}
    </Box>
  );
}
