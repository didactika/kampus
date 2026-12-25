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
 * The tab of a category other than its details: the roles given there, its permissions, its settings or what happened in
 * it. Each brings its code when it is the one open. While it comes, what the server drew stays in sight, and a change around
 * it does not draw it again.
 */

import dynamic from "next/dynamic";
import { memo } from "react";

import type { ScopeTab } from "./scope-tabs";
import type { ScopeData } from "./scope-data";

const ScopeGrants = dynamic(() => import("../roles/ScopeGrants").then((module) => module.ScopeGrants));
const ScopeOverrides = dynamic(() => import("../roles/ScopeOverrides").then((module) => module.ScopeOverrides));
const ScopeSettings = dynamic(() => import("../settings/ScopeSettings").then((module) => module.ScopeSettings));
const ActivityLog = dynamic(() => import("../system/ActivityLog").then((module) => module.ActivityLog));

/** The props of `ScopePanel`. */
export interface ScopePanelProps {
  readonly campus: string;
  readonly scope: string;
  readonly name: string;
  readonly tab: Exclude<ScopeTab, "details">;
  readonly data: ScopeData;
}

/** `<ScopePanel campus={campus} scope={category} name="Science" tab="roles" data={data} />` */
export const ScopePanel = memo(function ScopePanel({ campus, scope, name, tab, data }: ScopePanelProps) {
  if (tab === "roles") return <ScopeGrants campus={campus} scope={scope} kind="category" grants={data.grants} roles={data.roles} people={data.people} />;
  if (tab === "permissions") return <ScopeOverrides scope={scope} overrides={data.overrides} roles={data.roles} permissions={data.permissions} />;
  if (tab === "activity" && data.log) return <ActivityLog campus={campus} scope={scope} {...data.log} />;
  return <ScopeSettings scope={scope} name={name} settings={data.settings} installed={data.installed} />;
});
