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
 * The words of what happens behind the campus: the events and the tasks a module declares, from its texts
 * (`<module>.<event>.event`, `<module>.<task>.job`), and how each state is told.
 */

import type { StatusTone } from "@kampus/ui";

import { textOr, type Translate } from "../../../i18n/translator";

/** `eventName(t, "courses.course_created")`: what happened, or what is said otherwise. */
export function eventName(t: Translate, code: string, otherwise = code): string {
  return textOr(t, `${code}.event`, otherwise);
}

/** `jobName(t, "files.purge")`: what a task does, or what is said otherwise. */
export function jobName(t: Translate, code: string, otherwise = code): string {
  return textOr(t, `${code}.job`, otherwise);
}

/** `moduleOf("files.purge")`: the module or the plugin that declares an event or a task. */
export function moduleOf(code: string): string {
  return code.slice(0, code.indexOf("."));
}

/** The states of a task, in the order they are offered. */
export const JOB_STATES = ["queued", "running", "succeeded", "failed", "cancelled"] as const;

/** The state of a task. */
export type JobState = (typeof JOB_STATES)[number];

/** The tone of the state of a task. */
export const JOB_TONES: Readonly<Record<JobState, StatusTone>> = { queued: "info", running: "primary", succeeded: "success", failed: "danger", cancelled: "neutral" };

/**
 * `byModule(t, types, (type) => name)`: what modules declare as the options of a list, under the name of each module and
 * both in the order of their names.
 */
export function byModule<T extends { readonly code: string; readonly module: string }>(t: Translate, language: string, types: readonly T[], name: (type: T) => string): readonly { readonly value: string; readonly label: string; readonly group: string }[] {
  const order = new Intl.Collator(language).compare;
  return types
    .map((type) => ({ value: type.code, label: name(type), group: textOr(t, `${type.module}.name`, type.module) }))
    .sort((a, b) => order(a.group, b.group) || order(a.label, b.label));
}
