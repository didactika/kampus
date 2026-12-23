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
// @package   web/ui
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

"use client";

/** Text that is read out and not shown, for what the page tells by its place or its colour alone. */

import Box, { type BoxProps } from "@mui/material/Box";

/** The props of `VisuallyHidden`: those of the element it is, a `span` unless said otherwise. */
export type VisuallyHiddenProps = Omit<BoxProps, "sx"> & { readonly htmlFor?: string };

/** `<VisuallyHidden>3 not read</VisuallyHidden>` */
export function VisuallyHidden({ component = "span", ...rest }: VisuallyHiddenProps) {
  return (
    <Box
      component={component}
      {...rest}
      sx={{ position: "absolute", inlineSize: 1, blockSize: 1, m: 0, p: 0, border: 0, overflow: "hidden", clipPath: "inset(50%)", whiteSpace: "nowrap" }}
    />
  );
}
