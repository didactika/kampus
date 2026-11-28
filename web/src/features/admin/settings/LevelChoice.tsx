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

/** The level a page of settings shows and sets them at, the campus or the whole platform, chosen at its head. */

import ToggleButton from "@mui/material/ToggleButton";
import ToggleButtonGroup from "@mui/material/ToggleButtonGroup";
import { useRouter } from "next/navigation";

import { Icon } from "@kampus/ui";

import { useI18n } from "../../../i18n/I18nProvider";
import type { Level } from "./ModuleSettings";

/** `<LevelChoice level="campus" levels={["campus", "platform"]} />`: nothing when only one level is offered. */
export function LevelChoice({ level, levels }: { readonly level: Level["kind"]; readonly levels: readonly Level["kind"][] }) {
  const { t } = useI18n();
  const router = useRouter();
  if (levels.length < 2) return null;
  return (
    <ToggleButtonGroup
      exclusive
      size="small"
      value={level}
      aria-label={t("admin.level")}
      onChange={(_, next: Level["kind"] | null) => next && next !== level && router.push(next === "campus" ? "?" : `?level=${next}`)}
      sx={{ "& .MuiToggleButton-root": { textTransform: "none", px: 2, fontWeight: 600, gap: 1 } }}
    >
      <ToggleButton value="campus">
        <Icon name="school" size="small" />
        {t("admin.level.campus")}
      </ToggleButton>
      <ToggleButton value="platform">
        <Icon name="public" size="small" />
        {t("admin.level.platform")}
      </ToggleButton>
    </ToggleButtonGroup>
  );
}
