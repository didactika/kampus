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

/**
 * What holds something wider or taller than its place, such as a table: it scrolls on its own, and while there is more
 * than what shows the keyboard can reach it and scroll it with the arrows.
 */

import Box from "@mui/material/Box";
import { useEffect, useRef, useState, type ReactNode } from "react";

/** The props of `ScrollRegion`. */
export interface ScrollRegionProps {
  /** What it holds, for assistive technology. */
  readonly label: string;
  /** Whether it also scrolls down, at the height of most of the screen or of some pixels, so a sticky head stays in sight. */
  readonly tall?: boolean | number;
  /** Whether it is drawn as a card; without it, it has no edge of its own. */
  readonly framed?: boolean;
  /** Whether what it holds is about to change, such as while another page of a list is read: it shows faded. */
  readonly busy?: boolean;
  readonly children: ReactNode;
}

/** `<ScrollRegion label="Participants" framed><Table>…</Table></ScrollRegion>` */
export function ScrollRegion({ label, tall = false, framed = false, busy = false, children }: ScrollRegionProps) {
  const region = useRef<HTMLDivElement>(null);
  const [scrolls, setScrolls] = useState(false);

  useEffect(() => {
    const box = region.current;
    if (!box) return undefined;
    const measure = () => setScrolls(box.scrollWidth > box.clientWidth + 1 || box.scrollHeight > box.clientHeight + 1);
    const watch = new ResizeObserver(measure);
    watch.observe(box);
    if (box.firstElementChild) watch.observe(box.firstElementChild);
    return () => watch.disconnect();
  }, []);

  return (
    <Box
      ref={region}
      aria-busy={busy || undefined}
      {...(scrolls ? { role: "region", "aria-label": label, tabIndex: 0 } : {})}
      sx={{
        ...(tall ? { overflow: "auto", maxBlockSize: tall === true ? "70vh" : tall } : { overflowX: "auto" }),
        ...(framed ? { border: 1, borderColor: "divider", borderRadius: "var(--k-shape-large)", bgcolor: "background.paper" } : {}),
        "& > *": { opacity: busy ? 0.6 : 1, transition: "opacity var(--k-motion-short, 150ms)" },
        "&:focus-visible": { outline: "2px solid var(--k-palette-primary-main)", outlineOffset: -2 },
      }}
    >
      {children}
    </Box>
  );
}
