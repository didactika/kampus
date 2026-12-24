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

/**
 * The map of the administration: its categories and the pages of each, in the order they are shown. The settings have
 * one page per module that declares any, so a module or a plugin that adds settings adds its page.
 */

import { iconOf } from "@kampus/ui";

/** A page of the administration. */
export interface AdminPage {
  readonly href: string;
  /** The key of its name. */
  readonly label: string;
  readonly icon: string;
  /** The permissions that open it, any of which is enough; whoever holds none does not see it in the map. */
  readonly needs?: readonly string[];
}

/** A category of pages. */
export interface AdminCategory {
  readonly id: string;
  /** The key of its name. */
  readonly label: string;
  readonly pages: readonly AdminPage[];
}

/** The icons of the settings of the modules of the core. */
const MODULE_ICONS: Readonly<Record<string, string>> = {
  identity: "shield_person",
  plugins: "extension",
  courses: "school",
  notify: "notifications",
  progress: "trending_up",
  files: "attach_file",
  privacy: "verified",
  customise: "dashboard_customize",
};

/** The icon of the settings of a module: for a plugin, the one it brings as `icon`; otherwise, the one of settings. */
export function moduleIcon(module: string): string {
  const own = `${module}.icon`;
  return MODULE_ICONS[module] ?? (iconOf(own) ? own : "tune");
}

/** The start of the groups that hold the settings of an access method. */
export const METHOD = "method.";

/** The groups of settings managed from a page of their own rather than from the settings of their module. */
const OWN_PAGES: Readonly<Record<string, string>> = { "page.languages": "/admin/appearance/languages", "page.theme": "/admin/appearance/theme" };

/** The page of its own a group of settings is managed from, or null when it is shown with the settings of its module. */
export function ownPageOf(group: string): string | null {
  if (group.startsWith(METHOD)) return `/admin/people/methods/${group.slice(METHOD.length)}`;
  return OWN_PAGES[group] ?? null;
}

/** The page of the settings of a module. */
export function settingsHref(module: string): string {
  return `/admin/settings/${encodeURIComponent(module)}`;
}

/** The page a setting lives on: the one of its access method, or the settings of its module. */
export function settingHref(setting: { readonly module: string; readonly group: string; readonly key: string }): string {
  const page = ownPageOf(setting.group) ?? settingsHref(setting.module);
  return `${page}#${setting.key}`;
}

/** The modules with settings of their own page of settings: those with any not managed from a page of their own. */
export function settingModules(settings: readonly { readonly module: string; readonly group: string }[]): readonly string[] {
  return [...new Set(settings.filter((s) => ownPageOf(s.group) === null).map((s) => s.module))];
}

/**
 * `adminMap(["identity", "notify"], can)`: the categories with the pages whoever holds some permissions may open, and a
 * page of settings for each module given; a category without any is left out.
 */
export function adminMap(modules: readonly string[], can: readonly string[]): readonly AdminCategory[] {
  const opens = ({ needs }: AdminPage) => !needs || needs.some((permission) => can.includes(permission));
  return everyPage(modules)
    .map((category) => ({ ...category, pages: category.pages.filter(opens) }))
    .filter((category) => category.pages.length > 0);
}

/** Every category and page of the administration, whoever may open them. */
function everyPage(modules: readonly string[]): readonly AdminCategory[] {
  return [
    {
      id: "people",
      label: "admin.category.people",
      pages: [
        { href: "/admin/people", label: "admin.page.people", icon: "groups", needs: ["identity.account.read"] },
        { href: "/admin/people/groups", label: "admin.page.groups", icon: "diversity_3", needs: ["users.system_group.manage"] },
        { href: "/admin/people/methods", label: "admin.page.methods", icon: "key", needs: ["identity.provider.manage", "identity.policy.manage"] },
      ],
    },
    {
      id: "courses",
      label: "admin.category.courses",
      pages: [
        { href: "/admin/courses", label: "admin.page.courses", icon: "school", needs: ["courses.category.manage", "courses.course.create", "courses.course.update"] },
        { href: "/admin/courses/grading", label: "admin.page.grading", icon: "grading", needs: ["records.manage"] },
      ],
    },
    {
      id: "appearance",
      label: "admin.category.appearance",
      pages: [
        { href: "/admin/appearance/theme", label: "admin.page.theme", icon: "palette", needs: ["customise.theme.manage"] },
        { href: "/admin/appearance/menus", label: "admin.page.menus", icon: "menu", needs: ["customise.menu.manage"] },
        { href: "/admin/appearance/templates", label: "admin.page.templates", icon: "dashboard_customize", needs: ["customise.layout.manage"] },
        { href: "/admin/appearance/catalogue", label: "admin.page.catalogue", icon: "search", needs: ["courses.category.manage"] },
        { href: "/admin/appearance/terms", label: "admin.page.terms", icon: "translate", needs: ["customise.term.manage"] },
        { href: "/admin/appearance/languages", label: "admin.page.languages", icon: "language", needs: ["customise.language.manage"] },
        { href: "/admin/appearance/features", label: "admin.page.features", icon: "tune", needs: ["customise.flag.manage"] },
        { href: "/admin/appearance/fields", label: "admin.page.fields", icon: "edit_note", needs: ["customise.field.manage"] },
      ],
    },
    {
      id: "automation",
      label: "admin.category.automation",
      pages: [
        { href: "/admin/automation/rules", label: "admin.page.rules", icon: "bolt", needs: ["customise.rule.manage"] },
        { href: "/admin/automation/packages", label: "admin.page.packages", icon: "archive", needs: ["customise.package.manage"] },
      ],
    },
    {
      id: "plugins",
      label: "admin.category.plugins",
      pages: [
        { href: "/admin/plugins", label: "admin.page.plugins", icon: "extension", needs: ["plugins.manage"] },
        { href: "/admin/plugins/publishers", label: "admin.page.publishers", icon: "verified", needs: ["plugins.manage"] },
      ],
    },
    {
      id: "communication",
      label: "admin.category.communication",
      pages: [{ href: "/admin/communication/notifications", label: "admin.page.notifications", icon: "notifications", needs: ["notify.defaults.manage", "notify.template.manage"] }],
    },
    {
      id: "access",
      label: "admin.category.access",
      pages: [
        { href: "/admin/roles", label: "admin.page.roles", icon: "shield", needs: ["access.role.manage", "access.review"] },
        { href: "/admin/roles/check", label: "admin.page.check", icon: "help", needs: ["access.review"] },
      ],
    },
    {
      id: "privacy",
      label: "admin.category.privacy",
      pages: [
        { href: "/admin/privacy/requests", label: "admin.page.privacy.requests", icon: "inbox", needs: ["privacy.request.manage", "privacy.request.approve"] },
        { href: "/admin/privacy/policies", label: "admin.page.privacy.policies", icon: "description", needs: ["privacy.policy.manage"] },
        { href: "/admin/privacy/retention", label: "admin.page.privacy.retention", icon: "schedule", needs: ["privacy.retention.manage"] },
        { href: "/admin/privacy/holds", label: "admin.page.privacy.holds", icon: "gavel", needs: ["privacy.hold.manage"] },
      ],
    },
    {
      id: "system",
      label: "admin.category.system",
      pages: [
        { href: "/admin/system/activity", label: "admin.page.log", icon: "history", needs: ["events.audit.view"] },
        { href: "/admin/system/tasks", label: "admin.page.tasks", icon: "sync", needs: ["tasks.job.manage"] },
        { href: "/admin/system/schedules", label: "admin.page.schedules", icon: "event_repeat", needs: ["tasks.job.manage"] },
        { href: "/admin/system/failures", label: "admin.page.failures", icon: "error", needs: ["events.delivery.manage"] },
      ],
    },
    {
      id: "settings",
      label: "admin.category.settings",
      pages: modules.map((module) => ({ href: settingsHref(module), label: `${module}.name`, icon: moduleIcon(module) })),
    },
  ];
}

/** The page an address belongs to: the longest page address it starts with. */
export function pageOf(map: readonly AdminCategory[], path: string): { readonly category: AdminCategory; readonly page: AdminPage } | null {
  let best: { category: AdminCategory; page: AdminPage } | null = null;
  for (const category of map) {
    for (const page of category.pages) {
      const within = path === page.href || path.startsWith(`${page.href}/`);
      if (within && (!best || page.href.length > best.page.href.length)) best = { category, page };
    }
  }
  return best;
}
