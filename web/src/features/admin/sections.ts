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
 * The map of the administration: its tabs, the groups of each and the pages of each group, in the order they are shown.
 * The settings have one page per module that declares any, so a module or a plugin that adds settings adds its page.
 */

import { iconOf } from "@kampus/ui";

import { settingsName } from "../../i18n/names";
import type { Translate } from "../../i18n/translator";
import type { Report } from "../reports/types";

/** A page of the administration. */
export interface AdminPage {
  readonly href: string;
  /** The key of its name. */
  readonly label: string;
  readonly icon: string;
  /** The module it sets, for a page of settings. */
  readonly module?: string;
  /** The key of the line about it, when it is not that of its name with `.short`. */
  readonly about?: string;
  /** The permissions that open it, any of which is enough; whoever holds none does not see it in the map. */
  readonly needs?: readonly string[];
}

/** A group of pages. */
export interface AdminGroup {
  readonly id: string;
  /** The key of its name. */
  readonly label: string;
  readonly pages: readonly AdminPage[];
}

/** A tab of the administration. */
export interface AdminTab {
  readonly id: string;
  /** The key of its name. */
  readonly label: string;
  readonly groups: readonly AdminGroup[];
}

/** `pageName(t, page)`: the name of a page, that of its settings for a page of settings. */
export function pageName(t: Translate, page: AdminPage): string {
  return page.module === undefined ? t(page.label) : settingsName(t, page.module);
}

/** The icons of the settings of the modules of the core. */
const MODULE_ICONS: Readonly<Record<string, string>> = {
  identity: "shield_person",
  plugins: "tune",
  courses: "school",
  notify: "forum",
  progress: "trending_up",
  files: "attach_file",
  privacy: "verified",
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

/** What the address of the settings of a module starts with. */
const SETTINGS = "/admin/settings/";

/** The page of the settings of a module. */
export function settingsHref(module: string): string {
  return `${SETTINGS}${encodeURIComponent(module)}`;
}

/** The pages that show every setting of a module among what else they are for; its page of settings is for whoever may not open them. */
const SHOWN_IN: Readonly<Record<string, string>> = { records: "/admin/courses/grading" };

/** The page a setting lives on in a map: the one of its group, the one that shows those of its module, or the settings of its module. */
export function settingHref(map: readonly AdminTab[], setting: { readonly module: string; readonly group: string; readonly key: string }): string {
  const shown = pagesOf(map).find((page) => page.href === SHOWN_IN[setting.module]);
  const page = ownPageOf(setting.group) ?? shown?.href ?? settingsHref(setting.module);
  return `${page}#${setting.key}`;
}

/** The modules with settings of their own page of settings: those with any not managed from a page of their own. */
export function settingModules(settings: readonly { readonly module: string; readonly group: string }[]): readonly string[] {
  return [...new Set(settings.filter((s) => ownPageOf(s.group) === null).map((s) => s.module))];
}

/** The tab and the group of the settings of each module of the core; those of any other, which is a plugin, go to theirs. */
const SETTINGS_IN: Readonly<Record<string, readonly [tab: string, group: string]>> = {
  notify: ["general", "communication"],
  calendar: ["general", "communication"],
  privacy: ["general", "privacy"],
  identity: ["people", "entry"],
  users: ["people", "accounts"],
  access: ["people", "access"],
  courses: ["courses", "behaviour"],
  activities: ["courses", "behaviour"],
  enrol: ["courses", "behaviour"],
  progress: ["courses", "behaviour"],
  records: ["grades", "grades"],
  customise: ["appearance", "look"],
  files: ["system", "platform"],
  settings: ["system", "platform"],
  tasks: ["system", "platform"],
  events: ["system", "platform"],
};

/** Where the settings of a module that is not of the core go. */
const OF_PLUGINS = ["plugins", "plugins"] as const;

/** The address of a tab, and of the page of it with the links of its groups. */
export function tabHref(tab: string): string {
  return `/admin?tab=${tab}`;
}

/**
 * `adminMap(["identity", "notify"], can)`: the tabs with the pages whoever holds some permissions may open, and a page
 * of settings for each module given, unless a page of the group shows them already; a group without any page is left out,
 * and so is a tab without any group. The reports given, which are those the person may read, have a page each.
 */
export function adminMap(modules: readonly string[], can: readonly string[], reports: readonly Pick<Report, "code" | "text" | "icon">[] = []): readonly AdminTab[] {
  const opens = ({ needs }: AdminPage) => !needs || needs.some((permission) => can.includes(permission));
  const settings = modules.map((module) => ({ module, at: SETTINGS_IN[module] ?? OF_PLUGINS, page: { href: settingsHref(module), label: `admin.settings.${module}`, icon: moduleIcon(module), module } }));
  const offered: readonly AdminPage[] = reports.map(({ code, text, icon }) => ({ href: reportHref(code), label: text, icon, about: `${text}.about` }));
  return TABS.map((tab) => ({
    id: tab.id,
    label: `admin.tab.${tab.id}`,
    groups: tab.groups
      .map((group) => {
        const pages = [...group.pages.filter(opens), ...(group.id === REPORTS ? offered : [])];
        const shown = (module: string) => pages.some((page) => page.href === SHOWN_IN[module]);
        return {
          id: group.id,
          label: `admin.area.${group.id}`,
          pages: [...pages, ...settings.filter(({ module, at }) => at[0] === tab.id && at[1] === group.id && !shown(module)).map(({ page }) => page)],
        };
      })
      .filter((group) => group.pages.length > 0),
  })).filter((tab) => tab.groups.length > 0);
}

/** The group of the reports. */
const REPORTS = "reports";

/** The permissions of the reports of the core about the whole campus, any of which opens the administration. */
const READS = ["identity.account.read", "enrol.enrolment.read", "files.quota.manage"] as const;

/** `administers(can, settings.length)`: whether anything of the administration is for whoever holds some permissions in the campus. */
export function administers(can: ReadonlySet<string>, settings: number): boolean {
  return settings > 0 || READS.some((permission) => can.has(permission)) || adminMap([], [...can]).length > 0;
}

/** The page of a report about the campus. */
export function reportHref(code: string): string {
  return `/admin/reports/${encodeURIComponent(code)}`;
}

/** Every tab, with the groups and the pages of the core. */
const TABS: readonly { readonly id: string; readonly groups: readonly Omit<AdminGroup, "label">[] }[] = [
  {
    id: "general",
    groups: [
      {
        id: "campus",
        pages: [
          { href: "/admin/appearance/features", label: "admin.page.features", icon: "tune", needs: ["customise.flag.manage"] },
          { href: "/admin/appearance/languages", label: "admin.page.languages", icon: "language", needs: ["customise.language.manage"] },
          { href: "/admin/appearance/terms", label: "admin.page.terms", icon: "translate", needs: ["customise.term.manage"] },
        ],
      },
      { id: "communication", pages: [{ href: "/admin/communication/notifications", label: "admin.page.notifications", icon: "notifications", needs: ["notify.defaults.manage", "notify.template.manage"] }] },
      {
        id: "privacy",
        pages: [
          { href: "/admin/privacy/requests", label: "admin.page.privacy.requests", icon: "inbox", needs: ["privacy.request.manage", "privacy.request.approve"] },
          { href: "/admin/privacy/policies", label: "admin.page.privacy.policies", icon: "description", needs: ["privacy.policy.manage"] },
          { href: "/admin/privacy/retention", label: "admin.page.privacy.retention", icon: "schedule", needs: ["privacy.retention.manage"] },
          { href: "/admin/privacy/holds", label: "admin.page.privacy.holds", icon: "gavel", needs: ["privacy.hold.manage"] },
        ],
      },
      {
        id: "automation",
        pages: [
          { href: "/admin/automation/rules", label: "admin.page.rules", icon: "bolt", needs: ["customise.rule.manage"] },
          { href: "/admin/automation/packages", label: "admin.page.packages", icon: "archive", needs: ["customise.package.manage"] },
        ],
      },
    ],
  },
  {
    id: "people",
    groups: [
      {
        id: "accounts",
        pages: [
          { href: "/admin/people", label: "admin.page.people", icon: "groups", needs: ["identity.account.read"] },
          { href: "/admin/people/groups", label: "admin.page.groups", icon: "diversity_3", needs: ["users.system_group.manage"] },
        ],
      },
      { id: "entry", pages: [{ href: "/admin/people/methods", label: "admin.page.methods", icon: "key", needs: ["identity.provider.manage", "identity.policy.manage"] }] },
      {
        id: "access",
        pages: [
          { href: "/admin/roles", label: "admin.page.roles", icon: "shield", needs: ["access.role.manage", "access.review"] },
          { href: "/admin/roles/check", label: "admin.page.check", icon: "help", needs: ["access.review"] },
        ],
      },
    ],
  },
  {
    id: "courses",
    groups: [
      {
        id: "courses",
        pages: [
          { href: "/admin/courses", label: "admin.page.courses", icon: "school", needs: ["courses.category.manage", "courses.course.create", "courses.course.update"] },
          { href: "/admin/appearance/catalogue", label: "admin.page.catalogue", icon: "search", needs: ["courses.category.manage"] },
          { href: "/admin/appearance/fields", label: "admin.page.fields", icon: "edit_note", needs: ["customise.field.manage"] },
        ],
      },
      { id: "behaviour", pages: [] },
    ],
  },
  { id: "grades", groups: [{ id: "grades", pages: [{ href: "/admin/courses/grading", label: "admin.page.grading", icon: "grading", needs: ["records.manage"] }] }] },
  {
    id: "plugins",
    groups: [
      {
        id: "plugins",
        pages: [
          { href: "/admin/plugins", label: "admin.page.plugins", icon: "extension", needs: ["plugins.manage"] },
          { href: "/admin/plugins/publishers", label: "admin.page.publishers", icon: "verified", needs: ["plugins.manage"] },
        ],
      },
    ],
  },
  {
    id: "appearance",
    groups: [
      {
        id: "look",
        pages: [
          { href: "/admin/appearance/theme", label: "admin.page.theme", icon: "palette", needs: ["customise.theme.manage"] },
          { href: "/admin/appearance/menus", label: "admin.page.menus", icon: "menu", needs: ["customise.menu.manage"] },
          { href: "/admin/appearance/templates", label: "admin.page.templates", icon: "dashboard_customize", needs: ["customise.layout.manage"] },
        ],
      },
    ],
  },
  {
    id: "system",
    groups: [
      {
        id: "work",
        pages: [
          { href: "/admin/system/tasks", label: "admin.page.tasks", icon: "sync", needs: ["tasks.job.manage"] },
          { href: "/admin/system/schedules", label: "admin.page.schedules", icon: "event_repeat", needs: ["tasks.job.manage"] },
          { href: "/admin/system/failures", label: "admin.page.failures", icon: "error", needs: ["events.delivery.manage"] },
        ],
      },
      { id: "platform", pages: [] },
    ],
  },
  {
    id: "reports",
    groups: [
      { id: REPORTS, pages: [] },
      { id: "activity", pages: [{ href: "/admin/system/activity", label: "admin.page.log", icon: "history", needs: ["events.audit.view"] }] },
    ],
  },
];

/** Every page of a map, in its order. */
export function pagesOf(map: readonly AdminTab[]): readonly AdminPage[] {
  return map.flatMap((tab) => tab.groups.flatMap((group) => group.pages));
}

/** The page an address belongs to, with its group and its tab: the longest page address it starts with. */
export function pageOf(map: readonly AdminTab[], path: string): { readonly tab: AdminTab; readonly group: AdminGroup; readonly page: AdminPage } | null {
  let best: { tab: AdminTab; group: AdminGroup; page: AdminPage } | null = null;
  for (const tab of map) {
    for (const group of tab.groups) {
      for (const page of group.pages) {
        const within = path === page.href || path.startsWith(`${page.href}/`);
        if (within && (!best || page.href.length > best.page.href.length)) best = { tab, group, page };
      }
    }
  }
  return best;
}

/** The tab an address asks for, or the first one of the map when it asks for none, or for one the person does not have. */
export function tabOf(map: readonly AdminTab[], asked: string | null | undefined): AdminTab | undefined {
  return map.find((tab) => tab.id === asked) ?? map[0];
}
