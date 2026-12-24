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
 * The second step of a sign-in for an account that must have a second factor and has none: it adds an authenticator
 * app here, before the session opens, and the first code of the app proves it.
 */

import Alert from "@mui/material/Alert";
import Stack from "@mui/material/Stack";
import type { FormEvent } from "react";

import { Button, TextField } from "@kampus/ui";

import { browserApi } from "../../api/browser";
import type { TotpSetup } from "../../api/types";
import { useI18n } from "../../i18n/I18nProvider";
import { AppKey } from "../account/AppKey";
import { Failure } from "../shell/Failure";
import { useRead } from "../shell/useRead";
import { AuthHeading } from "./AuthHeading";
import { useSecondFactor, type PendingStep } from "./useSecondFactor";

/** `<SetUpFactor challenge={challenge} onSignedIn={enter} onEnded={again} />` */
export function SetUpFactor(step: PendingStep) {
  const { t } = useI18n();
  const { busy, problem, forget, prove } = useSecondFactor(step);
  const { data: setup, failure, again } = useRead<TotpSetup>("/identity/auth/second-factor/setup", (address) => browserApi(address, { method: "POST", body: { challenge: step.challenge } }));

  function confirm(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!setup) return;
    const code = String(new FormData(event.currentTarget).get("code") ?? "").replace(/\s/g, "");
    void prove({ kind: "enrol_totp", label: t("factor.method.totp"), secret: setup.secret, code });
  }

  if (failure) {
    return (
      <>
        <AuthHeading title={t("factor.setup.title")} />
        <Failure error={failure as Error} onRetry={again} />
      </>
    );
  }
  return (
    <>
      <AuthHeading title={t("factor.setup.title")} lead={t("factor.setup.lead")} />
      <Stack spacing={2.5} component="form" method="post" onSubmit={confirm} aria-label={t("factor.setup.title")}>
        <AppKey setup={setup} />
        <TextField name="code" label={t("totp.code")} autoComplete="one-time-code" inputMode="numeric" required onChange={forget} />
        {problem ? (
          <Alert severity="error" role="alert">
            {problem}
          </Alert>
        ) : null}
        <Button type="submit" variant="filled" size="large" busy={busy} disabled={!setup} fullWidth>
          {t("factor.setup.submit")}
        </Button>
      </Stack>
    </>
  );
}
