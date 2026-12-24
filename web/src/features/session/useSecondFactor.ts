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
 * Proving the second factor of a pending sign-in. The API takes one attempt for each sign-in: after a wrong code, or
 * when the sign-in waited too long, the person has to start again, and is told so where they do.
 */

import { useState } from "react";

import { browserApi } from "../../api/browser";
import { explain } from "../../api/explain";
import { ApiError, isAbsent } from "../../api/problem";
import { useI18n } from "../../i18n/I18nProvider";

/** What a step of a pending sign-in is given. */
export interface PendingStep {
  /** The one-time token of the sign-in that waits. */
  readonly challenge: string;
  /** Called once the session is open, with the recovery codes when a first factor was set up. */
  readonly onSignedIn: (codes: readonly string[] | null) => void;
  /** Called when the sign-in is over without a session, with why. */
  readonly onEnded: (why: string) => void;
}

/** The proof of a second factor, as the API takes it. */
export type Proof =
  | { readonly kind: "totp" | "email" | "recovery_code"; readonly code: string }
  | { readonly kind: "enrol_totp"; readonly label: string; readonly secret: string; readonly code: string };

/**
 * `const { busy, problem, prove } = useSecondFactor(step)`: sends proofs and codes by email for a sign-in.
 */
export function useSecondFactor({ challenge, onSignedIn, onEnded }: PendingStep) {
  const { t } = useI18n();
  const [busy, setBusy] = useState(false);
  const [problem, setProblem] = useState("");

  /** Runs a request of the sign-in; a refusal ends it, and any other failure leaves it to be tried again. */
  async function asking(request: () => Promise<void>): Promise<void> {
    setBusy(true);
    setProblem("");
    try {
      await request();
    } catch (failure) {
      if (failure instanceof ApiError && failure.code === "identity.token_invalid") onEnded(t("factor.expired"));
      // The first code of a new app may be tried again: the sign-in waits for it.
      else if (failure instanceof ApiError && failure.code === "identity.totp_code_wrong") setProblem(t("totp.failed"));
      else if (isAbsent(failure)) onEnded(t("factor.again"));
      else setProblem(explain(t, failure) ?? "");
    } finally {
      setBusy(false);
    }
  }

  return {
    busy,
    problem,
    forget: () => setProblem(""),
    prove: (proof: Proof) =>
      asking(async () => {
        const { recovery_codes } = await browserApi<{ readonly recovery_codes: readonly string[] | null }>("/identity/auth/second-factor", { method: "POST", body: { challenge, proof } });
        onSignedIn(recovery_codes);
      }),
    sendCode: (sent: () => void) =>
      asking(async () => {
        await browserApi("/identity/auth/second-factor/email-code", { method: "POST", body: { challenge } });
        sent();
      }),
  };
}
