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

/** The security of the account: changing the password, its second factors, and the sessions open on other devices, each of which can be closed. */

import Box from "@mui/material/Box";
import Stack from "@mui/material/Stack";

import { SectionCard } from "@kampus/ui";
import { useRouter } from "next/navigation";
import { useState } from "react";

import { browserApi } from "../../api/browser";
import { ApiError } from "../../api/problem";
import type { SecondFactor, SessionSummary } from "../../api/types";
import { useI18n } from "../../i18n/I18nProvider";
import { NewPasswordForm } from "../session/NewPasswordForm";
import { PasswordField } from "../session/PasswordField";
import { SessionList } from "./SessionList";
import { SecondFactors } from "./SecondFactors";
import { StepUpProvider } from "./StepUp";

/**
 * A form that changes the password, asking for the current one and the new one twice. When the session is too old for
 * a sensitive change, the current password the person just typed raises it first, so they are never asked twice. The
 * change ends every session, this one too, so the person signs in again with the new password.
 */
function PasswordForm() {
  const { t } = useI18n();
  const router = useRouter();
  const [wrong, setWrong] = useState("");

  async function change(password: string, form: FormData) {
    const current = String(form.get("current") ?? "");
    const send = () => browserApi("/identity/me/password", { method: "POST", body: { current, new: password } });
    setWrong("");
    try {
      await send();
    } catch (failure) {
      if (!(failure instanceof ApiError && failure.code === "identity.step_up_required")) throw failure;
      await browserApi("/identity/auth/step-up", { method: "POST", body: { password: current } });
      await send();
    }
    router.replace("/sign-in?changed=password");
    router.refresh();
  }

  return (
    <SectionCard icon="lock" title={t("password.title")}>
        <Box sx={{ maxInlineSize: 480 }}>
          <NewPasswordForm
            label={t("password.title")}
            submit={t("password.save")}
            onSubmit={change}
            describe={(failure) => {
              if (failure instanceof ApiError && (failure.code === "identity.password_wrong" || failure.status === 401)) {
                setWrong(t("password.current.wrong"));
                return t("password.current.wrong");
              }
              return undefined;
            }}
          >
            <PasswordField name="current" label={t("password.current")} autoComplete="current-password" required error={wrong || undefined} onChange={() => setWrong("")} />
          </NewPasswordForm>
        </Box>
    </SectionCard>
  );
}

/** `<SecurityPanel sessions={…} />` */
export function SecurityPanel({ sessions, factors }: { readonly sessions: readonly SessionSummary[]; readonly factors: readonly SecondFactor[] }) {
  const { t } = useI18n();
  return (
    <StepUpProvider>
      <Stack spacing={3}>
        <PasswordForm />
        <SecondFactors factors={factors} />
        <SessionList sessions={sessions} path="/identity/me/sessions" lead={t("sessions.lead")} />
      </Stack>
    </StepUpProvider>
  );
}
