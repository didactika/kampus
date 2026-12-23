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

/** The secret of an authenticator app: made here when there is no session to ask the server for one, and how it is written. */

/** A secret for an authenticator app, and the address the app reads from its QR code. */
export interface TotpSetup {
  readonly secret: string;
  readonly uri: string;
}

/** The name the app shows over the account. */
const ISSUER = "Kampus";

/** The letters and digits of base32. */
const BASE32 = "ABCDEFGHIJKLMNOPQRSTUVWXYZ234567";

/** The characters of a secret: 32 of five bits each are the 160 bits its algorithm uses. */
const LENGTH = 32;

/** The address an authenticator app reads for an account and its secret. */
export function totpUri(account: string, secret: string): string {
  const issuer = encodeURIComponent(ISSUER);
  return `otpauth://totp/${issuer}:${encodeURIComponent(account)}?secret=${secret}&issuer=${issuer}&algorithm=SHA1&digits=6&period=30`;
}

/** `newTotp("ana.lopez")`: a new secret for an account, from the random source of the browser. */
export function newTotp(account: string): TotpSetup {
  const secret = Array.from(crypto.getRandomValues(new Uint8Array(LENGTH)), (byte) => BASE32[byte % BASE32.length]).join("");
  return { secret, uri: totpUri(account, secret) };
}

/** The key in groups of four, easier to read and type. */
export function grouped(secret: string): string {
  return secret.replace(/(.{4})/g, "$1 ").trim();
}
