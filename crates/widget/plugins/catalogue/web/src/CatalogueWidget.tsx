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
// @package   @kampus/widget-catalogue
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------


/** The catalogue of courses as a widget of a page, with a way to the page of every course. */

import { CourseCatalogue, catalogueOf, listSizes, number, requestI18n, text, type WidgetProps } from "@kampus/web/host";

/** The sizes of page a widget sets, as "5, 10, 200"; none when empty or unreadable. */
function sizesOf(text: string | undefined): number[] | undefined {
  const sizes = (text ?? "").split(",").map((part) => Number(part.trim())).filter((size) => Number.isInteger(size) && size > 0);
  return sizes.length ? sizes : undefined;
}

/**
 * The catalogue as a widget: its heading, tools and pager stay in the height it is given, and the courses scroll between
 * them.
 */
export async function CatalogueWidget({ settings, context }: WidgetProps) {
  const [{ t }, catalogue, campusSizes] = await Promise.all([requestI18n(), catalogueOf(context.campus), listSizes()]);
  return (
    <CourseCatalogue
      catalogue={catalogue}
      inAddress={false}
      heading={settings["heading"]}
      view={text(settings, "view") === "list" ? "list" : "grid"}
      size={number(settings, "size", 8)}
      contained
      sizes={sizesOf(text(settings, "sizes")) ?? campusSizes}
      more={{ href: "/courses", label: t("catalogue.all") }}
    />
  );
}
