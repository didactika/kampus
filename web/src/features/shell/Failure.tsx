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
 * What a page, an area of one or a widget shows when it fails: what happened as far as it can be told, and a way to try
 * again when trying may help. What is around it keeps working.
 */

import Alert from "@mui/material/Alert";
import Stack from "@mui/material/Stack";
import { useEffect, useRef } from "react";

import { Button } from "@kampus/ui";

import { ApiError, statusOf } from "../../api/problem";
import { explain } from "../../api/explain";
import { useI18n } from "../../i18n/I18nProvider";

/** The props of `Failure`. */
export interface FailureProps {
  /** What failed, as a boundary was given it. */
  readonly error: Error & { readonly digest?: string };
  readonly onRetry: () => void;
  /** Whether it takes the focus when it shows, as a page that failed does. */
  readonly focused?: boolean;
}

/** `<Failure error={error} onRetry={reset} />` */
export function Failure({ error, onRetry, focused = false }: FailureProps) {
  const { t } = useI18n();
  const root = useRef<HTMLDivElement>(null);
  const status = statusOf(error);
  const denied = status === 403;
  useEffect(() => {
    if (focused) root.current?.focus();
  }, [focused]);
  return (
    <Stack ref={root} tabIndex={-1} spacing={2} sx={{ alignItems: "flex-start", outline: "none" }}>
      <Alert severity={denied ? "warning" : "error"} role="alert">
        {denied ? t("error.denied") : explain(t, status === null ? error : new ApiError(status, ""))}
      </Alert>
      {denied ? null : (
        <Button variant="tonal" icon="refresh" onClick={onRetry}>
          {t("error.retry")}
        </Button>
      )}
    </Stack>
  );
}
