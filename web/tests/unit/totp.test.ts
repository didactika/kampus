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

/** The secret of an authenticator app made in the browser, and what a sign-in asks of an account by its factors. */

import { describe, expect, it } from "vitest";

import { grouped, newTotp } from "../../src/features/account/totp";
import { neededBy } from "../../src/features/session/methods";

describe("the secret of an authenticator app", () => {
  it("has 160 bits in base32 and is never the same", () => {
    const secrets = Array.from({ length: 20 }, () => newTotp("ana").secret);
    for (const secret of secrets) expect(secret).toMatch(/^[A-Z2-7]{32}$/);
    expect(new Set(secrets).size).toBe(secrets.length);
  });

  it("goes in an address the app reads, with the account as the person writes it", () => {
    const { secret, uri } = newTotp("ana lopez@example.org");
    expect(uri).toBe(`otpauth://totp/Kampus:ana%20lopez%40example.org?secret=${secret}&issuer=Kampus&algorithm=SHA1&digits=6&period=30`);
  });

  it("is written in groups of four", () => {
    expect(grouped("ABCDEFGHIJ")).toBe("ABCD EFGH IJ");
  });
});

describe("what a sign-in asks for", () => {
  it("is the first factor of an account without any, also when a provider sends an empty list", () => {
    expect(neededBy([])).toEqual({ kind: "set_up" });
    expect(neededBy("".split(","))).toEqual({ kind: "set_up" });
  });

  it("is one of its factors or a recovery code", () => {
    expect(neededBy(["email", "totp"])).toEqual({ kind: "prove", methods: ["email", "totp", "recovery_code"] });
  });

  it("is a recovery code when this client knows none of its factors", () => {
    expect(neededBy(["passkey"])).toEqual({ kind: "prove", methods: ["recovery_code"] });
  });
});
