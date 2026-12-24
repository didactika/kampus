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

/** The pages of a list, in the words of the client; and a list the page already holds, shown a page at a time. */

import { useMemo, useState, type ReactNode } from "react";

import { Pager, pageSize, type PagerProps } from "@kampus/ui";

import { useI18n } from "../../i18n/I18nProvider";
import { TABLE_SIZE, TABLE_SIZES } from "./pages";

/** `<ListPager total={62} page={0} size={12} onPage={…} onSize={…} />` */
export function ListPager(props: Omit<PagerProps, "labels">) {
  const { t } = useI18n();
  const labels = useMemo(
    () => ({
      perPage: t("pager.perpage"),
      all: t("pager.all"),
      previous: t("pager.previous"),
      next: t("pager.next"),
      range: (from: number, to: number, total: number, more: boolean) => t(more ? "pager.range.more" : "pager.range", { from, to, total }),
    }),
    [t],
  );
  return <Pager {...props} labels={labels} />;
}

/** What `usePages` gives. */
export interface Pages<T> {
  /** The items of the page shown. */
  readonly shown: readonly T[];
  /** Its pager, or nothing for a list that fits in the smallest page. */
  readonly pager: ReactNode;
}

/**
 * `const { shown, pager } = usePages(rows)`: a list the page holds whole, a page at a time, so a course of thousands of
 * people is not drawn at once; a list that gets shorter, such as by a search, goes back to a page it has.
 */
export function usePages<T>(items: readonly T[], preferred: number = TABLE_SIZE): Pages<T> {
  const [asked, setAsked] = useState(preferred);
  const [wanted, setWanted] = useState(0);
  const size = pageSize(asked, items.length, preferred, TABLE_SIZES);
  const per = size === 0 ? Math.max(items.length, 1) : size;
  const page = Math.min(wanted, Math.max(0, Math.ceil(items.length / per) - 1));
  const shown = useMemo(() => items.slice(page * per, (page + 1) * per), [items, page, per]);
  const pager =
    items.length > TABLE_SIZES[0] ? (
      <ListPager
        total={items.length}
        page={page}
        size={size}
        sizes={TABLE_SIZES}
        onPage={setWanted}
        onSize={(next) => {
          setAsked(next);
          setWanted(0);
        }}
      />
    ) : null;
  return { shown, pager };
}
