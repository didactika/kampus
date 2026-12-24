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

"use client";

/**
 * A thin line that tells the next page is on its way: it shows a moment after a link of the client is followed and goes
 * when the address changes. A page is not drawn until it is known to exist, so nothing else tells that it is read.
 */

import Fade from "@mui/material/Fade";
import LinearProgress from "@mui/material/LinearProgress";
import { usePathname, useSearchParams } from "next/navigation";
import { useEffect, useState } from "react";

import { useI18n } from "../../i18n/I18nProvider";
import { leadsTo } from "./leads-to";

/** How long a page may take before anything tells it is on its way, in milliseconds. */
const SOON = 150;
/** How long the line stays when the address never changes, such as when a page sends back to the one open. */
const PATIENCE = 15_000;

/** `<NavigationProgress />` at the foot of the bar. */
export function NavigationProgress() {
  const { t } = useI18n();
  const path = usePathname();
  const search = useSearchParams().toString();
  const [going, setGoing] = useState(false);
  useEffect(() => setGoing(false), [path, search]);
  useEffect(() => {
    // The link of the router has answered the click by the time it reaches the window; one that a page keeps does not.
    const follow = (event: MouseEvent) => {
      const to = leadsTo(event, window.location);
      if (to) setGoing(true);
    };
    window.addEventListener("click", follow);
    return () => window.removeEventListener("click", follow);
  }, []);
  useEffect(() => {
    if (!going) return undefined;
    const timer = window.setTimeout(() => setGoing(false), PATIENCE);
    return () => window.clearTimeout(timer);
  }, [going]);
  return (
    <Fade in={going} unmountOnExit style={{ transitionDelay: going ? `${SOON}ms` : "0ms" }}>
      <LinearProgress color="inherit" aria-label={t("loading")} sx={{ position: "absolute", insetInline: 0, insetBlockEnd: 0, blockSize: 3 }} />
    </Fade>
  );
}
