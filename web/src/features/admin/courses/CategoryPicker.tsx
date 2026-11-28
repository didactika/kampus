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
 * Chooses a category of the campus from its tree, opened on demand: the top of the tree when moving a category there
 * is allowed, and never a category being moved or one under it.
 */

import Box from "@mui/material/Box";
import ButtonBase from "@mui/material/ButtonBase";
import IconButton from "@mui/material/IconButton";
import { useEffect, useState } from "react";

import { Icon } from "@kampus/ui";

import { browserApi } from "../../../api/browser";
import type { Category } from "../../../api/types";
import { useI18n } from "../../../i18n/I18nProvider";

/** The value of the top of the tree. */
export const TOP = "";

/** The props of `CategoryPicker`. */
export interface CategoryPickerProps {
  readonly campus: string;
  /** The category chosen, `TOP` for the top of the tree, or null for none yet. */
  readonly value: string | null;
  readonly onChange: (category: string) => void;
  /** Whether the top of the tree may be chosen. */
  readonly top?: boolean;
  /** Categories that cannot be chosen, nor anything under them. */
  readonly excluded?: readonly string[];
}

/** The categories under a parent, read once it is opened. */
function useChildren(campus: string, parent: string | null, open: boolean) {
  const [children, setChildren] = useState<readonly Category[] | null>(null);
  useEffect(() => {
    if (!open || children !== null) return undefined;
    let current = true;
    browserApi<Category[]>(`/courses/campuses/${campus}/categories${parent ? `?parent=${parent}` : ""}`)
      .then((list) => current && setChildren(list))
      .catch(() => current && setChildren([]));
    return () => {
      current = false;
    };
  }, [campus, parent, open, children]);
  return children;
}

/** A category of the picker and the ones under it. */
function Choice({ campus, category, depth, value, onChange, excluded }: { readonly campus: string; readonly category: Category; readonly depth: number } & Omit<CategoryPickerProps, "campus" | "top">) {
  const { t } = useI18n();
  const [open, setOpen] = useState(false);
  const children = useChildren(campus, category.id, open);
  if (excluded?.includes(category.id)) return null;
  const chosen = value === category.id;
  return (
    <li>
      <Box sx={{ display: "flex", alignItems: "center", pl: depth * 1.5 }}>
        <IconButton size="small" aria-label={open ? t("admin.courses.close", { name: category.name }) : t("admin.courses.open", { name: category.name })} aria-expanded={open} onClick={() => setOpen(!open)}>
          <Icon name={open ? "keyboard_arrow_down" : "chevron_right"} size="small" />
        </IconButton>
        <ButtonBase
          aria-pressed={chosen}
          onClick={() => onChange(category.id)}
          sx={{ flex: 1, justifyContent: "flex-start", gap: 1, px: 1, py: 0.75, borderRadius: 2, textAlign: "start", typography: "body2", fontWeight: chosen ? 700 : 500, bgcolor: chosen ? "color-mix(in srgb, var(--k-palette-primary-main) 12%, transparent)" : "transparent", "&:hover": { bgcolor: "action.hover" } }}
        >
          <Icon name={chosen ? "check_circle" : "category"} size="small" />
          {category.name}
        </ButtonBase>
      </Box>
      {open && children?.length ? (
        <Box component="ul" sx={{ listStyle: "none", m: 0, p: 0 }}>
          {children.map((child) => (
            <Choice key={child.id} campus={campus} category={child} depth={depth + 1} value={value} onChange={onChange} excluded={excluded} />
          ))}
        </Box>
      ) : null}
    </li>
  );
}

/** `<CategoryPicker campus={campus} value={chosen} onChange={choose} top excluded={[moving]} />` */
export function CategoryPicker({ campus, value, onChange, top = false, excluded = [] }: CategoryPickerProps) {
  const { t } = useI18n();
  const roots = useChildren(campus, null, true);
  return (
    <Box component="ul" aria-label={t("admin.courses.tree")} sx={{ listStyle: "none", m: 0, p: 1, border: 1, borderColor: "divider", borderRadius: 3, maxBlockSize: 360, overflowY: "auto" }}>
      {top ? (
        <li>
          <ButtonBase
            aria-pressed={value === TOP}
            onClick={() => onChange(TOP)}
            sx={{ inlineSize: "100%", justifyContent: "flex-start", gap: 1, px: 1, py: 0.75, borderRadius: 2, typography: "body2", fontWeight: value === TOP ? 700 : 500, bgcolor: value === TOP ? "color-mix(in srgb, var(--k-palette-primary-main) 12%, transparent)" : "transparent" }}
          >
            <Icon name={value === TOP ? "check_circle" : "account_tree"} size="small" />
            {t("admin.courses.top")}
          </ButtonBase>
        </li>
      ) : null}
      {(roots ?? []).map((category) => (
        <Choice key={category.id} campus={campus} category={category} depth={0} value={value} onChange={onChange} excluded={excluded} />
      ))}
    </Box>
  );
}
