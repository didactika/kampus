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

/** How many people a report lists, with the way to write to them, or why one message does not reach so many. */

import Stack from "@mui/material/Stack";
import Typography from "@mui/material/Typography";
import { useId } from "react";

import { Button } from "@kampus/ui";

import { useI18n } from "../../i18n/I18nProvider";

/** The most people one message goes to. */
export const MOST_WRITTEN = 500;

/** The props of `PeopleListed`. */
export interface PeopleListedProps {
  /** How many it lists, where that is known. */
  readonly many: number | null;
  /** Opens the message to them, for whoever may write. */
  readonly onWrite?: (() => void) | undefined;
}

/** `<PeopleListed many={12} onWrite={open} />` */
export function PeopleListed({ many, onWrite }: PeopleListedProps) {
  const { t } = useI18n();
  const about = useId();
  const over = many !== null && many > MOST_WRITTEN;
  return (
    <Stack direction="row" spacing={1.5} useFlexGap sx={{ alignItems: "center", justifyContent: "space-between", flexWrap: "wrap" }}>
      <Typography id={about} variant="body2" color="text.secondary" sx={{ flex: "1 1 240px" }}>
        {[many === null ? [] : t("reports.people", { n: many }), onWrite && over ? t("reports.write.most", { most: MOST_WRITTEN }) : []].flat().join(". ")}
      </Typography>
      {onWrite ? (
        <Button variant="tonal" size="small" icon="mail" disabled={over} aria-describedby={about} onClick={onWrite}>
          {t("reports.write")}
        </Button>
      ) : null}
    </Stack>
  );
}
