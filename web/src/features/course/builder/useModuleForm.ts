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
 * What a person is changing of a course module, in a dialog or on a page of its own: its title, whether it is shown and
 * listed, the settings of its type, who may open it and what completes it. Only what the person changed is saved, and
 * what could not be read is never written over.
 */

import { useEffect, useState } from "react";

import { browserApi } from "../../../api/browser";
import type { CourseModule } from "../../../api/types";
import { useI18n } from "../../../i18n/I18nProvider";
import { useAction } from "../../shell/useAction";
import { type Read, useRead } from "../../shell/useRead";
import { saveModule } from "./builder-api";
import { type Access, conditionsOf } from "./conditions";
import type { ModuleType } from "./types";

/** What a course module has of its own, as a form holds it. */
export interface ModuleDraft {
  readonly title: string;
  readonly shown: boolean;
  readonly listed: boolean;
  readonly settings: Readonly<Record<string, unknown>>;
}

/** The draft a course module starts from. */
export const draftOf = (module: CourseModule): ModuleDraft => ({
  title: module.title,
  shown: module.visibility.mode !== "hidden",
  listed: module.on_course_page,
  settings: { ...(module.settings as Record<string, unknown>) },
});

/** The rules a type adds to those of every course module: those this one requires, and all it offers. */
export interface TypeRules {
  readonly required: readonly string[];
  readonly offered: readonly { readonly code: string; readonly summary: string }[];
}

/** What `useModuleForm` gives to the fields and to whatever holds them. */
export interface ModuleForm {
  readonly module: CourseModule | null;
  readonly type: ModuleType | undefined;
  readonly draft: ModuleDraft;
  readonly change: (part: Partial<ModuleDraft>) => void;
  /** The rules that complete it as the course has them. */
  readonly required: Read<readonly string[]>;
  /** The rules its type adds, as the course has them. */
  readonly typed: Read<TypeRules>;
  /** What the person changed of the rules, of those of its type and of the access; nothing while they are as the course has them. */
  readonly rules: readonly string[] | null;
  readonly setRules: (rules: readonly string[]) => void;
  readonly typeRules: readonly string[] | null;
  readonly setTypeRules: (rules: readonly string[]) => void;
  readonly access: Access | null;
  readonly setAccess: (access: Access) => void;
  /** How many times it was saved or given up, so what was read of it is read again. */
  readonly round: number;
  readonly problems: Readonly<Record<string, string>>;
  readonly busy: boolean;
  /** Whether it may be saved. */
  readonly ready: boolean;
  /** Whether there is anything to save. */
  readonly dirty: boolean;
  readonly save: () => void;
  readonly discard: () => void;
  readonly run: ReturnType<typeof useAction>["run"];
}

/** The draft of no course module. */
const NOTHING: ModuleDraft = { title: "", shown: true, listed: true, settings: {} };

/** `const form = useModuleForm(module, type, close)`; `onSaved` is told once everything is kept. */
export function useModuleForm(module: CourseModule | null, type: ModuleType | undefined, onSaved: () => void): ModuleForm {
  const { t } = useI18n();
  const { busy, run, problems, forget } = useAction({ otherwise: t("builder.failed") });
  const start = module ? draftOf(module) : NOTHING;
  const [base, setBase] = useState(start);
  const [draft, setDraft] = useState(start);
  const [version, setVersion] = useState(module?.version ?? 0);
  const [access, setAccess] = useState<Access | null>(null);
  const [rules, setRules] = useState<readonly string[] | null>(null);
  const [typeRules, setTypeRules] = useState<readonly string[] | null>(null);
  const [round, setRound] = useState(0);
  const required = useRead<readonly string[]>(module && `/progress/course-modules/${module.id}/rules`);
  const typed = useRead<TypeRules>(module && `/progress/course-modules/${module.id}/type-rules`);

  /** Starts again from what the course has. */
  const settle = (kept: ModuleDraft) => {
    setBase(kept);
    setDraft(kept);
    setAccess(null);
    setRules(null);
    setTypeRules(null);
    setRound((n) => n + 1);
    forget();
  };

  // Only another course module starts the draft again: a refresh of the page while it is open keeps what is typed.
  useEffect(() => {
    if (!module) return;
    setVersion(module.version);
    settle(draftOf(module));
  }, [module?.id]);

  const save = () =>
    module &&
    void run(
      async () => {
        const own = `/activities/course-modules/${module.id}`;
        // What is saved first has a new version, for another try when what follows fails.
        setVersion((await saveModule({ ...module, version }, draft)).version);
        if (rules) await browserApi(`/progress/course-modules/${module.id}/rules`, { method: "PUT", body: { kinds: rules } });
        if (typeRules) await browserApi(`/progress/course-modules/${module.id}/type-rules`, { method: "PUT", body: { rules: typeRules } });
        const conditions = conditionsOf(access);
        if (conditions !== undefined) await browserApi(`${own}/conditions`, { method: "PUT", body: conditions });
        if (rules) required.again();
        if (typeRules) typed.again();
        settle(draft);
        onSaved();
      },
      { done: t("builder.module.saved") },
    );

  return {
    module,
    type,
    draft,
    change: (part) => {
      if (part.title !== undefined) forget("title");
      if (part.settings) for (const [key, value] of Object.entries(part.settings)) if (value !== draft.settings[key]) forget(`settings.${key}`);
      setDraft((now) => ({ ...now, ...part }));
    },
    required,
    typed,
    rules,
    setRules,
    typeRules,
    setTypeRules,
    access,
    setAccess,
    round,
    problems,
    busy,
    ready: Boolean(draft.title.trim()),
    dirty: rules !== null || typeRules !== null || access !== null || JSON.stringify(draft) !== JSON.stringify(base),
    save,
    discard: () => settle(base),
    run,
  };
}
