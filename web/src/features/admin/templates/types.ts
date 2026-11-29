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

/** What the administration of page templates reads: templates, their audiences and what they reach. */

/** The page kinds a template arranges, in the order they are offered. */
export const TEMPLATE_KINDS = ["customise.dashboard", "courses.course"] as const;

/** A page kind a template arranges. */
export type TemplateKind = (typeof TEMPLATE_KINDS)[number];

/** A page template as listed. */
export interface TemplateSummary {
  readonly id: string;
  readonly scope: string;
  readonly page_kind: string;
  readonly code: string;
  readonly labels: Readonly<Record<string, string>>;
  readonly position: number;
  readonly locked: boolean;
  /** Whether it belongs to a scope above, and is only read here. */
  readonly inherited: boolean;
  readonly version: number;
}

/** Something a template reaches, named for the reader. */
export interface AudienceLabel {
  readonly id: string;
  readonly label: string;
  readonly detail: string | null;
}

/** A role a template reaches, within a scope or wherever it is held. */
export interface RoleAudience {
  readonly role: string;
  readonly within: string | null;
}

/** A page template with whom or what it reaches. */
export interface TemplateView extends TemplateSummary {
  readonly audiences: {
    readonly accounts: readonly AudienceLabel[];
    readonly roles: readonly RoleAudience[];
    readonly places: readonly AudienceLabel[];
    readonly groups: readonly AudienceLabel[];
    readonly group_sets: readonly AudienceLabel[];
    readonly system_groups: readonly AudienceLabel[];
  };
}

/** What a template reaches, and how many of them arranged their page themselves. */
export interface Reach {
  readonly reached: number;
  readonly own: number;
}

/** The tabs of a page template. */
export const TEMPLATE_TABS = ["arrangement", "audience", "apply"] as const;

/** A tab of a page template. */
export type TemplateTab = (typeof TEMPLATE_TABS)[number];

/** The name of a template in a language, or in any it has. */
export function labelOf(template: Pick<TemplateSummary, "labels" | "code">, language: string): string {
  return template.labels[language] ?? Object.values(template.labels)[0] ?? template.code;
}

/** A code made from a name: lower case letters, digits and underscores. */
export function codeOf(name: string): string {
  const folded = name
    .normalize("NFD")
    .replace(/\p{Diacritic}/gu, "")
    .toLowerCase()
    .replace(/[^a-z0-9]+/g, "_")
    .replace(/^_+|_+$/g, "");
  return folded.slice(0, 60) || "template";
}
