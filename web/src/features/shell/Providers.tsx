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

/** What every page sits in: the theme of its scope, its language and the region of toasts. */

import type { ReactNode } from "react";

import { KampusThemeProvider, ToastProvider, type ScopeTheme } from "@kampus/ui";

import { I18nProvider } from "../../i18n/I18nProvider";
import { translator } from "../../i18n/translator";

/** The props of `Providers`. */
export interface ProvidersProps {
  /** The language of the page. */
  readonly language: string;
  /** The languages the site speaks. */
  readonly languages: readonly string[];
  /** The theme of the scope of the page. */
  readonly theme: ScopeTheme;
  /** The page. */
  readonly children: ReactNode;
}

/** Wraps a page in its theme, its language and its toasts. */
export function Providers({ language, languages, theme, children }: ProvidersProps) {
  return (
    <KampusThemeProvider theme={theme}>
      <I18nProvider language={language} languages={languages}>
        <ToastProvider closeLabel={translator(language)("toast.close")}>{children}</ToastProvider>
      </I18nProvider>
    </KampusThemeProvider>
  );
}
