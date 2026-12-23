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

/** What the client reads of privacy: policies, requests, holds and how long data is kept. */

import type { Schema } from "@kampus/sdk";

import type { StatusTone } from "@kampus/ui";

/** A policy of the campus in its latest version, with when the reader accepted it. */
export type Policy = Schema<"Policy">;
/** A legal hold. */
export type Hold = Schema<"Hold">;
/** How long a category of personal data is kept. */
export type Retention = Schema<"Retention">;

/** A request about the personal data of someone. */
export interface PrivacyRequest {
  readonly id: string;
  readonly account: string;
  readonly kind: string;
  readonly state: string;
  readonly created_at: string;
  readonly due_at: string;
  readonly completed_at: string | null;
  readonly expires_at: string | null;
  readonly reason: string | null;
  readonly decision_reason: string | null;
  readonly items: readonly { readonly category: string; readonly state: string; readonly error: string | null }[];
}

/** What a person may ask about their data. */
export const REQUEST_KINDS = ["export", "deletion"] as const;

/** The states a request goes through. */
export const REQUEST_STATES = ["awaiting_approval", "pending", "held", "completed", "rejected", "failed", "expired"] as const;

/** Something about a person, with their name. */
export type Named<T> = T & { readonly name: string };

/** The tone of the state of a request. */
export function stateTone(state: string): StatusTone {
  if (state === "completed") return "success";
  if (state === "rejected" || state === "failed") return "danger";
  if (state === "awaiting_approval" || state === "held") return "warning";
  return "neutral";
}
