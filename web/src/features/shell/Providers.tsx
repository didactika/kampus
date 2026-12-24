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

import { IconShapesProvider, KampusThemeProvider, ToastProvider, type ScopeTheme } from "@kampus/ui";

import { I18nProvider, useI18n } from "../../i18n/I18nProvider";
import type { Words } from "../../i18n/translator";
import type { PluginNames } from "../../api/types";
import "../../plugins/icons.generated";
import { AddressLink } from "./AddressLink";

/** The props of `Providers`. */
export interface ProvidersProps {
  /** The language of the page. */
  readonly language: string;
  /** The languages the site speaks. */
  readonly languages: readonly string[];
  /** The time zone of the profile of the person, when they chose one. */
  readonly timeZone: string | null;
  /** The words of the campus. */
  readonly words: Words;
  /** The texts and the icons of the plugins the campus installed. */
  readonly plugins: PluginNames;
  /** The theme of the scope of the page. */
  readonly theme: ScopeTheme;
  /** The page. */
  readonly children: ReactNode;
}

/** The region of toasts, in the language of the page. */
function Toasts({ children }: { readonly children: ReactNode }) {
  const { t } = useI18n();
  return <ToastProvider closeLabel={t("toast.close")}>{children}</ToastProvider>;
}

/** Wraps a page in its theme, its language and its toasts; the addresses of its buttons open with the router. */
export function Providers({ language, languages, timeZone, words, plugins, theme, children }: ProvidersProps) {
  return (
    <KampusThemeProvider theme={theme} link={AddressLink}>
      <I18nProvider language={language} languages={languages} timeZone={timeZone} words={words} more={plugins.texts}>
        <IconShapesProvider shapes={plugins.icons}>
          <Toasts>{children}</Toasts>
        </IconShapesProvider>
      </I18nProvider>
    </KampusThemeProvider>
  );
}
