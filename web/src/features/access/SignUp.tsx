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
 * Creating an account where the campus lets visitors do it: the email, and the policies of the campus, read and
 * accepted. The answer is the same whether the email has an account, so the page never tells who has one.
 */

import Alert from "@mui/material/Alert";
import Checkbox from "@mui/material/Checkbox";
import FormControlLabel from "@mui/material/FormControlLabel";
import InputAdornment from "@mui/material/InputAdornment";
import Link from "@mui/material/Link";
import Stack from "@mui/material/Stack";
import Typography from "@mui/material/Typography";
import { useState, type FormEvent } from "react";

import { Button, Icon, TextField } from "@kampus/ui";

import { browserApi } from "../../api/browser";
import { explain, fieldProblems } from "../../api/explain";
import { useI18n } from "../../i18n/I18nProvider";
import { PolicyDialog } from "../privacy/PolicyDialog";
import type { Policy } from "../privacy/types";
import { BackToSignIn, Outcome, StepHeading } from "./Outcome";

/** `<SignUp policies={policies} />` */
export function SignUp({ policies }: { readonly policies: readonly Policy[] }) {
  const { t } = useI18n();
  const [busy, setBusy] = useState(false);
  const [sent, setSent] = useState(false);
  const [accepted, setAccepted] = useState(false);
  const [problem, setProblem] = useState("");
  const [wrong, setWrong] = useState("");
  const [reading, setReading] = useState<Policy | null>(null);

  async function send(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    const email = String(new FormData(event.currentTarget).get("email") ?? "").trim();
    setBusy(true);
    setProblem("");
    setWrong("");
    try {
      await browserApi("/identity/auth/sign-up", { method: "POST", body: { email, accepted_terms: true } });
      setSent(true);
    } catch (failure) {
      const field = fieldProblems(t, failure)["email"];
      if (field) setWrong(field);
      else setProblem(explain(t, failure, { "identity.sign_up_closed": t("signup.closed") }) ?? "");
      setBusy(false);
    }
  }

  if (sent) {
    return (
      <Outcome title={t("signup.title")} severity="info">
        {t("signup.sent")}
      </Outcome>
    );
  }
  return (
    <>
      <StepHeading title={t("signup.title")} lead={t("signup.lead")} />
      <Stack component="form" method="post" spacing={2.5} onSubmit={(event) => void send(event)} aria-label={t("signup.title")}>
        <TextField
          name="email"
          type="email"
          label={t("recovery.email")}
          autoComplete="email"
          required
          autoFocus
          error={wrong || undefined}
          onChange={() => setWrong("")}
          startAdornment={
            <InputAdornment position="start">
              <Icon name="mail" size="small" />
            </InputAdornment>
          }
        />
        {policies.length ? (
          <div>
            <FormControlLabel control={<Checkbox required checked={accepted} onChange={(event) => setAccepted(event.target.checked)} />} label={t("signup.accept")} />
            <Stack component="ul" spacing={0.5} sx={{ m: 0, pl: 4.5, listStyle: "none" }}>
              {policies.map((policy) => (
                <li key={policy.id}>
                  <Link component="button" type="button" variant="body2" onClick={() => setReading(policy)}>
                    {policy.title}
                  </Link>
                </li>
              ))}
            </Stack>
          </div>
        ) : null}
        {problem ? (
          <Alert severity="error" role="alert">
            {problem}
          </Alert>
        ) : null}
        <Button type="submit" variant="filled" size="large" fullWidth busy={busy} disabled={policies.length > 0 && !accepted}>
          {t("signup.submit")}
        </Button>
        <Typography variant="caption" color="text.secondary">
          {t("signup.next")}
        </Typography>
      </Stack>
      <BackToSignIn />
      <PolicyDialog policy={reading} onClose={() => setReading(null)} />
    </>
  );
}
