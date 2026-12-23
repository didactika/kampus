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

/** How grades are shown in a place and below it: its scales, its letters and its settings, for a course or the whole campus. */

import Stack from "@mui/material/Stack";

import type { LetterSet, Scale, ScopeSetting } from "../../../api/types";
import { ScopeSettings } from "../../admin/settings/ScopeSettings";
import { LettersEditor } from "./LettersEditor";
import { ScalesEditor } from "./ScalesEditor";

/** The props of `GradingPanel`. */
export interface GradingPanelProps {
  /** The place. */
  readonly scope: string;
  readonly name: string;
  /** The scales offered there. */
  readonly scales: readonly Scale[];
  /** The letters that apply there. */
  readonly letters: LetterSet | null;
  /** The settings of how grades are shown; none for whoever may not change settings. */
  readonly settings: readonly ScopeSetting[];
  readonly installed: Readonly<Record<string, readonly string[]>>;
}

/** `<GradingPanel scope={course.scope} name={course.full_name} scales={scales} letters={letters} settings={settings} installed={INSTALLED} />` */
export function GradingPanel({ scope, name, scales, letters, settings, installed }: GradingPanelProps) {
  return (
    <Stack spacing={2.5}>
      {settings.length ? <ScopeSettings scope={scope} name={name} settings={settings} installed={installed} /> : null}
      <ScalesEditor scope={scope} scales={scales} />
      <LettersEditor scope={scope} letters={letters} />
    </Stack>
  );
}
