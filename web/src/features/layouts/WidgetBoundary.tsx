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

"use client";

/**
 * What keeps a widget that fails from taking the page with it: the rest of the page stays, and the widget says that it
 * could not be loaded and offers to try again. Plugins of anyone render on the same page, so none can break another.
 */

import Card from "@mui/material/Card";
import CardContent from "@mui/material/CardContent";
import Typography from "@mui/material/Typography";

import { Button } from "@kampus/ui";
import { unstable_rethrow, useRouter } from "next/navigation";
import { Component, startTransition, type ReactNode } from "react";

import { useI18n } from "../../i18n/I18nProvider";

/** `<WidgetFailed onRetry={…} />`: a widget that could not be loaded, with a way to ask for the page again; `onRetry` goes with it. */
export function WidgetFailed({ onRetry }: { readonly onRetry?: () => void }) {
  const { t } = useI18n();
  const router = useRouter();
  return (
    <Card role="alert">
      <CardContent sx={{ display: "flex", flexDirection: "column", alignItems: "flex-start", gap: 1 }}>
        <Typography variant="body2" color="text.secondary">
          {t("widget.failed")}
        </Typography>
        <Button
          variant="text"
          size="small"
          icon="refresh"
          onClick={() =>
            startTransition(() => {
              router.refresh();
              onRetry?.();
            })
          }
        >
          {t("error.retry")}
        </Button>
      </CardContent>
    </Card>
  );
}

/** `<WidgetBoundary>{…}</WidgetBoundary>`: shows `WidgetFailed` when what it holds fails to render, until it is tried again. */
export class WidgetBoundary extends Component<{ readonly children: ReactNode }, { readonly failed: boolean }> {
  override state = { failed: false };

  /** Marks it failed; a redirection or a page that is not found is not a failure and goes on its way. */
  static getDerivedStateFromError(error: unknown) {
    unstable_rethrow(error);
    return { failed: true };
  }

  override render() {
    return this.state.failed ? <WidgetFailed onRetry={() => this.setState({ failed: false })} /> : this.props.children;
  }
}
