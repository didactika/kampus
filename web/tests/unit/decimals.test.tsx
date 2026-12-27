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

/** Numbers with decimals, written with the mark of the language of the page. */

import { act, useState } from "react";
import { createRoot } from "react-dom/client";
import { describe, expect, it, vi } from "vitest";

import { DecimalField } from "../../src/features/shell/DecimalField";
import { decimalOf, isDecimal, numberIn } from "../../src/i18n/decimals";
import { formatsOf } from "../../src/i18n/translator";
import "./support/render";

vi.mock("../../src/i18n/I18nProvider", () => ({ useI18n: () => formatsOf("es", "UTC") }));

describe("a number with decimals", () => {
  it("is read with a comma or a point, also while it is not finished", () => {
    expect(["7,5", " 7.5 ", "7,", ",5", "-,5", "-2", ""].map(decimalOf)).toEqual(["7.5", "7.5", "7", "0.5", "-0.5", "-2", ""]);
    expect(["seven", "1.2.3", ".", "-"].map(decimalOf)).toEqual(["seven", "1.2.3", ".", "-"]);
    expect(["7,5", "0", "", "seven"].map(numberIn)).toEqual([7.5, 0, null, null]);
  });

  it("is the same however many zeros it ends with, and none is not zero", () => {
    expect(isDecimal("7,50", "7.5")).toBe(true);
    expect(isDecimal("7,5", 7.5)).toBe(true);
    expect(isDecimal("", 0)).toBe(false);
    expect(isDecimal("", null)).toBe(true);
    expect(isDecimal("7", "7.5")).toBe(false);
  });

  it("is written in a field with the mark of the language and all its decimals", () => {
    expect(formatsOf("es", "UTC").typed("1234.123456")).toBe("1234,123456");
    expect(formatsOf("en", "UTC").typed(8.5)).toBe("8.5");
  });
});

describe("the field of a number with decimals", () => {
  it("shows the mark of the language, keeps what is written and gives it as the API does", async () => {
    const told: string[] = [];
    function Page() {
      const [value, setValue] = useState("8.5");
      return <DecimalField label="Grade" value={value} onChange={(next) => (told.push(next), setValue(next))} />;
    }
    const place = document.body.appendChild(document.createElement("div"));
    await act(async () => createRoot(place).render(<Page />));
    const field = place.querySelector("input")!;
    expect(field.value).toBe("8,5");
    const setter = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value")!.set!;
    for (const text of ["7", "7,", "7,0", "7,05", "7.05", "many", ""]) {
      await act(async () => {
        setter.call(field, text);
        field.dispatchEvent(new Event("input", { bubbles: true }));
      });
      expect(field.value).toBe(text);
    }
    expect(told).toEqual(["7", "7", "7.0", "7.05", "7.05", "many", ""]);
  });
});
