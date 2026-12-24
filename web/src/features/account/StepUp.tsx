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
 * Raising the session for a sensitive change. When the API answers that the sign-in is too old, a dialog asks for
 * the password once, raises the session and runs the change again; closing it gives the change up.
 */

import { createContext, useCallback, useContext, useRef, useState, type ReactNode } from "react";

import { browserApi } from "../../api/browser";
import { Cancelled, explain } from "../../api/explain";
import { ApiError, isAbsent } from "../../api/problem";
import { useI18n } from "../../i18n/I18nProvider";
import { PasswordField } from "../session/PasswordField";
import { FormDialog } from "../shell/FormDialog";

/** Runs a sensitive change, raising the session first when the API asks for it. */
type Guard = <T>(change: () => Promise<T>) => Promise<T>;

const StepUpContext = createContext<Guard | null>(null);

/** What the API answers when it asks for a recent sign-in. */
const ASKED = ["identity.step_up_required", "access.step_up_required"];

/** Whether a failure is the API asking for a recent sign-in. */
function needsStepUp(failure: unknown): boolean {
  return failure instanceof ApiError && ASKED.includes(failure.code);
}

/** Gives the pages under it `useStepUp`. */
export function StepUpProvider({ children }: { readonly children: ReactNode }) {
  const { t } = useI18n();
  const [open, setOpen] = useState(false);
  const [busy, setBusy] = useState(false);
  const [wrong, setWrong] = useState("");
  const waiting = useRef<{ resolve: () => void; reject: (reason: unknown) => void } | null>(null);

  const guard = useCallback<Guard>(async (change) => {
    try {
      return await change();
    } catch (failure) {
      if (!needsStepUp(failure)) throw failure;
      await new Promise<void>((resolve, reject) => {
        waiting.current = { resolve, reject };
        setWrong("");
        setOpen(true);
      });
      return change();
    }
  }, []);

  function cancel() {
    setOpen(false);
    waiting.current?.reject(new Cancelled());
    waiting.current = null;
  }

  async function confirm(form: HTMLFormElement) {
    const password = String(new FormData(form).get("password") ?? "");
    setBusy(true);
    try {
      await browserApi("/identity/auth/step-up", { method: "POST", body: { password } });
      setOpen(false);
      waiting.current?.resolve();
      waiting.current = null;
    } catch (failure) {
      setWrong(isAbsent(failure) ? t("stepup.failed") : (explain(t, failure) ?? ""));
    } finally {
      setBusy(false);
    }
  }

  return (
    <StepUpContext.Provider value={guard}>
      {children}
      <FormDialog open={open} title={t("stepup.title")} lead={t("stepup.lead")} submit={t("stepup.submit")} icon="lock" busy={busy} maxWidth="xs" onSubmit={(form) => void confirm(form)} onClose={cancel}>
        <PasswordField name="password" label={t("signin.password")} autoComplete="current-password" required autoFocus error={wrong || undefined} onChange={() => setWrong("")} />
      </FormDialog>
    </StepUpContext.Provider>
  );
}

/** `const guard = useStepUp(); await guard(() => browserApi(...))` */
export function useStepUp(): Guard {
  const guard = useContext(StepUpContext);
  if (!guard) throw new Error("useStepUp needs a StepUpProvider");
  return guard;
}
