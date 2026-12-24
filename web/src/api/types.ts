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
 * What the shell reads from the API, by the names its pages use: each an alias of a schema the server publishes,
 * generated in `@kampus/sdk`, so a field the client reads is a field the server sends.
 */

import type { Answer, Schema } from "@kampus/sdk";

/** The account that is signed in. */
export type Me = Schema<"Account">;
/** An account of the campus with the name it shows. */
export type Person = Schema<"NamedAccount">;
/** A category of courses. */
export type Category = Schema<"Category">;
/** The profile of the person: names, language and time zone. */
export type Profile = Schema<"Profile">;
/** An open session of the person. */
export type SessionSummary = Schema<"SessionSummary">;
export type SecondFactor = Schema<"SecondFactor">;
/** A course. */
export type Course = Schema<"Course">;
/** A page of the courses of a category. */
export type CoursePage = Answer<"/courses/categories/{id}/courses">;
/** A course with its owners, as one course is read. */
export type CourseWithOwners = Schema<"WithOwners">;
/** Where a course is in its life. */
export type CourseState = Schema<"CourseState">;
/** A section of a course. */
export type Section = Schema<"Section">;
/** A course module. */
export type CourseModule = Schema<"Module">;
/** A grade of the person. */
export type Grade = Schema<"Grade">;
/** A place in a course the person asked for. */
export type OwnRequest = Schema<"OwnRequest">;
/** A version of a scale to grade with. */
export type Scale = Schema<"Scale">;
/** The letters of a place. */
export type LetterSet = Schema<"LetterSet">;
/** What the records of a course hold. */
export type Tree = Schema<"Tree">;
/** The state of the person on a course module. */
export type ActivityState = Schema<"ActivityState">;
/** The dates and limits of a course module as they apply to a person. */
export type ActivityValues = Schema<"Values">;
/** What a person must meet to open a course module, with whether they meet it. */
export type Requirement = Schema<"Requirement">;
/** One thing a calendar shows. */
export type CalendarItem = Schema<"Item">;
/** A page of the inbox. */
export type Inbox = Schema<"Inbox">;
/** A notification of the inbox. */
export type Notification = Schema<"Notification">;
/** How the person wants a type of notification on a channel. */
export type Preference = Schema<"Preference">;
/** The layout of a page kind in a scope, as the reader sees it. */
export type Layout = Schema<"Layout">;
/** A widget in a region of a page, with its settings. */
export type Placement = Schema<"Placement">;
/** A widget that may be placed on a page. */
export type AvailableWidget = Schema<"AvailableWidget">;
/** A navigation menu of a scope. */
export type Menu = Schema<"Menu">;
/** An item of a navigation menu. */
export type MenuItem = Schema<"MenuItem">;

/** What the pages write and draw of the plugins the campus installed. */
export type PluginNames = Schema<"PluginNames">;
/** Something a plugin shows. */
export type PluginShown = Schema<"PluginShown">;
/** What an action of a plugin ended in. */
export type PluginActed = Schema<"PluginActed">;

/** A plugin of the campus, as it is listed. */
export type PluginInfo = Schema<"PluginInfo">;
/** A plugin with everything there is to know of it. */
export type PluginDetail = Schema<"PluginDetail">;
/** A page of the plugins of the campus. */
export type PluginPage = Answer<"/plugins/installations">;
/** Something a plugin asks for. */
export type PluginAsked = Schema<"PluginDetail">["granted"][number];
/** A page of the failures of a plugin. */
export type PluginFailurePage = Answer<"/plugins/installations/{component}/failures">;
/** A publisher whose signature is trusted. */
export type Publisher = Schema<"Publisher">;

/** A setting of a widget as its module declares it; the API sends it as free JSON. */
export interface DeclaredSetting {
  readonly key: string;
  readonly kind:
    | { readonly type: "boolean" }
    | { readonly type: "choice"; readonly options: readonly string[] }
    | { readonly type: "integer"; readonly min: number; readonly max: number }
    | { readonly type: "text"; readonly max: number }
    | { readonly type: "rich_text"; readonly max: number };
  readonly default: unknown;
  /** Whether it may not be left empty. */
  readonly required?: boolean;
  /** Whether a text takes one value per language. */
  readonly translatable?: boolean;
}

/** A setting of a scope, as its administration reads and changes it. */
export type ScopeSetting = Schema<"ScopeSetting">;

/** The type and bounds of a setting. */
export type StoredKind = Schema<"StoredKind">;

/** A role of a campus with its values. */
export type RoleView = Schema<"RoleView">;

/** A role a scope may be seen as. */
export type ViewAsRole = Schema<"ViewAsRole">;

/** A scope seen as a role by the browser. */
export type ViewAs = Schema<"ViewAs">;

/** A scope and how far above another it is. */
export type PathScope = Schema<"PathScope">;

/** The course or the category of a scope, by its name. */
export type NamedPlace = Schema<"NamedPlace">;

/** A declared permission. */
export type PermissionInfo = Schema<"PermissionInfo">;
/** A permission whose value differs between a role and its template. */
export type RoleDifference = Schema<"RoleDifference">;

/** A role granted in a scope. */
export type GrantView = Schema<"GrantView">;
/** Someone who holds a role in a scope, with their name. */
export type RoleMember = Schema<"RoleMember">;
/** The secret of a new authenticator app and the link its code carries. */
export type TotpSetup = Schema<"TotpSetup">;

/** The decision of a check, with its explanation. */
export type Decision = Schema<"Decision">;
/** The brand that applies in a scope: its name, its logo and its mark. */
export type Brand = Schema<"Brand">;

/** What the audit log keeps of something that happened. */
export type AuditEntry = Schema<"AuditEntry">;
/** A page of the audit log. */
export type AuditPage = Answer<"/events/scopes/{scope}/audit">;
/** A type of event the audit log keeps. */
export type AuditedType = Schema<"AuditedType">;
/** The course or the category a scope is in. */
export type Whereabouts = Schema<"Whereabouts">;
/** The reaction of a module to an event. */
export type Delivery = Schema<"Delivery">;
/** A page of the reactions of the modules. */
export type DeliveryPage = Answer<"/events/deliveries">;
/** A task done behind the campus. */
export type Job = Schema<"Job">;
/** A page of the tasks. */
export type JobPage = Answer<"/tasks/jobs">;
/** A task with each time it was tried. */
export type JobDetail = Schema<"JobDetail">;
/** A type of task. */
export type JobType = Schema<"JobType">;
/** When a task that repeats is done. */
export type Schedule = Schema<"Schedule">;

/** What a scope calls something of the campus, such as a course. */
export type Term = Schema<"Term">;
