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

/**
 * How plugins are told to whoever manages them: their names, which the installed ones bring in their languages and the
 * others have in the texts of the client, their types, where each is in its life, and what each asks to do.
 */

import { iconOf, type StatusTone } from "@kampus/ui";

import type { PluginInfo } from "../../../api/types";
import { componentAbout, componentName } from "../../../i18n/names";
import { textOr, type Translate } from "../../../i18n/translator";

/** The extension of a package. */
export const PACKAGE = ".kplugin";

/** The address of a plugin in the administration. */
export const pluginHref = (component: string): string => `/admin/plugins/${encodeURIComponent(component)}`;

/** The text of a language, or the English one. */
const said = (texts: Readonly<Record<string, string>>, language: string): string | undefined => texts[language] ?? texts["en"];

/** The name of a plugin, or its code when nothing names it. */
export function pluginName(t: Translate, language: string, plugin: Pick<PluginInfo, "component" | "name">): string {
  return said(plugin.name, language) ?? componentName(t, plugin.component);
}

/** What a plugin says of itself, when it does. */
export function pluginAbout(t: Translate, language: string, plugin: Pick<PluginInfo, "component" | "about">): string | undefined {
  return said(plugin.about, language) ?? componentAbout(t, plugin.component);
}

/** The name of a type of plugin. */
export const typeName = (t: Translate, type: string): string => textOr(t, `plugins.type.${type}`, type);

/** The types in the order they are looked for; those that are not here go after them. */
const TYPE_ORDER: readonly string[] = ["activity", "widget", "outline", "local"];

/** The plugins of a type. */
export interface TypeGroup {
  readonly type: string;
  readonly plugins: readonly PluginInfo[];
}

/** `byType(plugins)`: the plugins of each type, in the order they came, the types that are looked for the most first. */
export function byType(plugins: readonly PluginInfo[]): readonly TypeGroup[] {
  const place = (type: string) => (TYPE_ORDER.includes(type) ? TYPE_ORDER.indexOf(type) : TYPE_ORDER.length);
  const types = [...new Set(plugins.map((plugin) => plugin.type))].sort((a, b) => place(a) - place(b));
  return types.map((type) => ({ type, plugins: plugins.filter((plugin) => plugin.type === type) }));
}

/** The name of the plugins of a type together. */
export const typesName = (t: Translate, type: string): string => textOr(t, `plugins.types.${type}`, typeName(t, type));

/** The icon of a plugin: the one it brings, the one it says of what it adds, or the one of a plugin that has none. */
export function pluginIcon(plugin: Pick<PluginInfo, "component" | "icon"> & Partial<Pick<PluginInfo, "symbol">>): string {
  const own = `${plugin.component}.icon`;
  return plugin.icon || iconOf(own) ? own : (plugin.symbol ?? "extension");
}

/** Where a plugin is in its life, as people are told. */
export type Standing = "waiting" | "failing" | "stopped" | "disabled" | "enabled";

/** `standingOf(plugin)`: what matters of where it is: one that is enabled and could not start does not run. */
export function standingOf(plugin: Pick<PluginInfo, "state" | "reason" | "problem" | "kind">): Standing {
  if (plugin.state === "waiting") return "waiting";
  if (plugin.state === "disabled") return plugin.reason === "failures" ? "failing" : "disabled";
  return plugin.problem && plugin.kind === "installed" ? "stopped" : "enabled";
}

/** The tone of each. */
export const STANDING_TONES: Readonly<Record<Standing, StatusTone>> = { waiting: "info", failing: "danger", stopped: "danger", disabled: "neutral", enabled: "success" };

/** Whether somebody has to look at a plugin: it waits to be granted, a new version does, or it does not run as it should. */
export function needsReview(plugin: PluginInfo): boolean {
  return plugin.waiting !== null || plugin.problem !== null || ["waiting", "failing"].includes(standingOf(plugin));
}

/** The start of the capability to reach a host of the internet. */
const HTTP = "http:";

/** What a plugin asks to do, in plain words, with the host it would reach when it is that. */
export function capabilityWords(t: Translate, capability: string): { readonly name: string; readonly about: string } {
  if (capability.startsWith(HTTP)) {
    const host = capability.slice(HTTP.length);
    return { name: t("plugins.capability.http", { host }), about: t("plugins.capability.http.about", { host }) };
  }
  const key = `plugins.capability.${capability.replace(":", "_")}`;
  return { name: textOr(t, key, capability), about: textOr(t, `${key}.about`, "") };
}

/** The tone of each risk. */
export const RISK_TONES: Readonly<Record<string, StatusTone>> = { low: "neutral", medium: "warning", high: "danger" };

/** What a plugin was doing when it failed, or the words of the platform for it. */
export const duringName = (t: Translate, during: string): string => textOr(t, `plugins.during.${during}`, during);

/** How a plugin failed. */
export const failureName = (t: Translate, kind: string): string => textOr(t, `plugins.failure.${kind}`, t("plugins.failure.other"));
