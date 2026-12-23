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

/** The second step of a sign-in: a code of the authenticator app, one sent by email or a recovery code. */

import Alert from "@mui/material/Alert";
import Stack from "@mui/material/Stack";
import ToggleButton from "@mui/material/ToggleButton";
import ToggleButtonGroup from "@mui/material/ToggleButtonGroup";
import Typography from "@mui/material/Typography";
import { useState, type FormEvent } from "react";

import { Button, TextField } from "@kampus/ui";

import { useI18n } from "../../i18n/I18nProvider";
import { AuthHeading } from "./AuthHeading";
import type { Method } from "./methods";
import { useSecondFactor, type PendingStep } from "./useSecondFactor";

/** `<ProveFactor challenge={challenge} methods={methods} onSignedIn={enter} onEnded={again} />` */
export function ProveFactor({ methods, ...step }: PendingStep & { readonly methods: readonly [Method, ...Method[]] }) {
  const { t } = useI18n();
  const [method, setMethod] = useState<Method>(methods[0]);
  const [sent, setSent] = useState(false);
  const { busy, problem, forget, prove, sendCode } = useSecondFactor(step, t("factor.again"));

  function verify(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    void prove({ kind: method, code: String(new FormData(event.currentTarget).get("code") ?? "").trim() });
  }

  return (
    <>
      <AuthHeading title={t("factor.title")} lead={t("factor.lead")} />
      <Stack spacing={2.5} component="form" method="post" onSubmit={verify} aria-label={t("factor.title")}>
        {methods.length > 1 ? (
          <ToggleButtonGroup
            exclusive
            fullWidth
            size="small"
            color="primary"
            value={method}
            aria-label={t("factor.method")}
            onChange={(_, value: Method | null) => {
              if (value) setMethod(value);
              forget();
            }}
          >
            {methods.map((m) => (
              <ToggleButton key={m} value={m} sx={{ textTransform: "none", fontWeight: 600 }}>
                {t(`factor.method.${m}`)}
              </ToggleButton>
            ))}
          </ToggleButtonGroup>
        ) : null}
        {method === "email" ? (
          <Stack direction="row" spacing={1.5} sx={{ alignItems: "center" }}>
            <Button variant="tonal" icon="mail" busy={busy} onClick={() => void sendCode(() => setSent(true))}>
              {sent ? t("factor.resend") : t("factor.send")}
            </Button>
            {sent ? (
              <Typography variant="body2" color="text.secondary" role="status">
                {t("factor.sent")}
              </Typography>
            ) : null}
          </Stack>
        ) : null}
        <TextField
          key={method}
          name="code"
          label={method === "recovery_code" ? t("factor.method.recovery_code") : t("factor.code")}
          autoComplete="one-time-code"
          inputMode={method === "recovery_code" ? "text" : "numeric"}
          required
          autoFocus
        />
        {problem ? (
          <Alert severity="error" role="alert">
            {problem}
          </Alert>
        ) : null}
        <Button type="submit" variant="filled" size="large" busy={busy} fullWidth>
          {t("factor.submit")}
        </Button>
      </Stack>
    </>
  );
}
