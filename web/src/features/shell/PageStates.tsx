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

/** What the place of a page shows while the page is read, and when it fails; the frame around it keeps working. */

import Box from "@mui/material/Box";
import { useRouter } from "next/navigation";
import { startTransition } from "react";

import { Loading } from "@kampus/ui";

import { useI18n } from "../../i18n/I18nProvider";
import { Failure } from "./Failure";

/** A page being read: the loading indicator, announced. */
export function PageLoading() {
  const { t } = useI18n();
  return (
    <Box sx={{ display: "grid", placeItems: "center", minBlockSize: "40vh" }}>
      <Loading label={t("loading")} />
    </Box>
  );
}

/** What a boundary of a page is given. */
export interface PageFailureProps {
  readonly error: Error & { digest?: string };
  readonly reset: () => void;
}

/** A page that failed: what happened, and a way to ask the server for it again. */
export function PageFailure({ error, reset }: PageFailureProps) {
  const router = useRouter();
  return (
    <Failure
      focused
      error={error}
      // Drawing again what the server already gave would only fail again, so the page is asked for first.
      onRetry={() =>
        startTransition(() => {
          router.refresh();
          reset();
        })
      }
    />
  );
}
