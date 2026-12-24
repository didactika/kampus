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

/** An icon that is not defined draws nothing and fails nowhere, so every name written in the client is looked for here. */

import { describe, expect, it } from "vitest";

import { SYMBOLS } from "../../ui/src/icons/symbols.generated";
import { sources, textOf } from "./sources";

/** The names of icons a source writes: `icon="…"`, `<Icon name="…"`, `icon: "…"`, the choices of `icon={…}` and the tables `ICONS`. */
function iconsIn(text: string): string[] {
  const written = [...text.matchAll(/\bicon="(\w+)"|<Icon name="(\w+)"|\bicon: "(\w+)"/g)].map((found) => found[1] ?? found[2] ?? found[3]!);
  const chosen = [...text.matchAll(/(?:\bicon|<Icon name)=\{([^{}]*)\}/g)].flatMap((found) => [...found[1]!.matchAll(/[?:] "(\w+)"/g)].map((choice) => choice[1]!));
  const tables = [...text.matchAll(/\bICONS\b[^=]*= \{([^}]*)\}/g)].flatMap((found) => [...found[1]!.matchAll(/: "(\w+)"/g)].map((entry) => entry[1]!));
  return [...written, ...chosen, ...tables];
}

describe("icons", () => {
  it("are defined for every name the client writes", () => {
    const missing = ["web/src", "crates"].flatMap(sources).flatMap((file) =>
      iconsIn(textOf(file))
        .filter((name) => !(name in SYMBOLS))
        .map((name) => `${name} in ${file}`),
    );
    expect(missing).toEqual([]);
  }, 30_000);
});
