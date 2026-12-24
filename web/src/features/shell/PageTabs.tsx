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

/** The parts of a page as tabs in its address, so each is opened and shared by itself. */

import Tab from "@mui/material/Tab";
import Tabs from "@mui/material/Tabs";
import Link from "next/link";

import { Icon } from "@kampus/ui";

/** A part of a page. */
export interface PageTab {
  /** What the address asks it by. */
  readonly id: string;
  readonly label: string;
  readonly icon: string;
}

/** The props of `PageTabs`. */
export interface PageTabsProps {
  /** The address of the page; the first tab is there, the others at `?tab=`. */
  readonly base: string;
  readonly tab: string;
  /** What the parts are of, for assistive technology. */
  readonly label: string;
  readonly tabs: readonly PageTab[];
}

/** `<PageTabs base="/courses/1/grades" tab="report" label="Grades" tabs={[{ id: "report", label: "Report", icon: "grading" }]} />` */
export function PageTabs({ base, tab, label, tabs }: PageTabsProps) {
  return (
    <Tabs value={tab} variant="scrollable" allowScrollButtonsMobile aria-label={label}>
      {tabs.map(({ id, label: name, icon }, at) => (
        <Tab key={id} value={id} component={Link} href={at === 0 ? base : `${base}?tab=${id}`} label={name} icon={<Icon name={icon} size="small" />} iconPosition="start" />
      ))}
    </Tabs>
  );
}
