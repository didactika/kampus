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
 * Editing the texts of a widget on the widget itself. While its page is arranged, the frame of a widget gives its
 * settings to what it renders; a text marked as editable then becomes a field in the same place and the same
 * typography, and a rich text an editor, in every language installed when the setting is translatable. Outside the
 * editor they only show their text, in the language of the reader, and the fields are not even loaded.
 */

import Typography, { type TypographyProps } from "@mui/material/Typography";
import { createContext, lazy, Suspense, useContext, type ReactNode } from "react";

import type { DeclaredSetting } from "../../api/types";
import { useI18n } from "../../i18n/I18nProvider";
import { RichText } from "./RichText";
import { translated } from "./translated";

const EditingText = lazy(() => import("./EditingText").then((module) => ({ default: module.EditingText })));
const EditingRichText = lazy(() => import("./EditingText").then((module) => ({ default: module.EditingRichText })));

/** The settings of a widget being arranged, and how to change one. */
export interface EditInPlaceValue {
  readonly settings: Readonly<Record<string, unknown>>;
  readonly declared: readonly DeclaredSetting[];
  /** The name of a setting as people read it, in the language of the page. */
  readonly nameOf: (key: string) => string;
  readonly set: (key: string, value: unknown) => void;
}

const EditInPlaceContext = createContext<EditInPlaceValue | null>(null);

/** Gives the settings of a widget being arranged to what it renders. */
export function EditInPlaceProvider({ value, children }: { readonly value: EditInPlaceValue | null; readonly children: ReactNode }) {
  return <EditInPlaceContext.Provider value={value}>{children}</EditInPlaceContext.Provider>;
}

/** The props of `EditableText`. */
export interface EditableTextProps {
  /** Its typography. */
  readonly variant?: TypographyProps["variant"];
  /** The element it is, such as `h2`. */
  readonly component?: "h1" | "h2" | "h3" | "h4" | "p" | "span";
  readonly id?: string;
  readonly sx?: TypographyProps["sx"];
  /** The key of the setting it edits. */
  readonly setting: string;
  /** Its value as the server gave it: a text, or one per language. */
  readonly value: unknown;
  /** What it shows when it is empty, such as a greeting; nothing when there is none. */
  readonly fallback?: string;
  /** What it says while it is written and empty; the fallback when there is none. */
  readonly placeholder?: string;
}

/** `<EditableText setting="heading" value={settings.heading} fallback={t("home.greeting")} variant="h1" />` */
export function EditableText(props: EditableTextProps) {
  const { setting, value, fallback = "", variant, component = "p", id, sx } = props;
  const { language } = useI18n();
  const edit = useContext(EditInPlaceContext);
  const shown = translated(edit?.settings[setting] ?? value, language) || fallback;
  const reading = shown ? (
    <Typography variant={variant} component={component} id={id} sx={sx}>
      {shown}
    </Typography>
  ) : null;
  return edit ? (
    <Suspense fallback={reading}>
      <EditingText {...props} edit={edit} />
    </Suspense>
  ) : (
    reading
  );
}

/** The props of `EditableRichText`. */
export interface EditableRichTextProps {
  readonly setting: string;
  readonly value: unknown;
  readonly placeholder?: string;
}

/** `<EditableRichText setting="text" value={settings.text} />` */
export function EditableRichText(props: EditableRichTextProps) {
  const { language } = useI18n();
  const edit = useContext(EditInPlaceContext);
  const shown = translated(edit?.settings[props.setting] ?? props.value, language);
  const reading = shown ? <RichText html={shown} /> : null;
  return edit ? (
    <Suspense fallback={reading}>
      <EditingRichText {...props} edit={edit} />
    </Suspense>
  ) : (
    reading
  );
}
