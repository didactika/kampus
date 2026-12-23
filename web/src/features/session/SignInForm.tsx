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
 * The sign-in: the name and the password first, then, when the account has one, a second factor (a code of the
 * authenticator app, a code sent by email or a recovery code). An account that must give one and has none sets up its
 * authenticator app there. One clear message when something is not right.
 */

import Alert from "@mui/material/Alert";
import InputAdornment from "@mui/material/InputAdornment";
import Link from "@mui/material/Link";
import Stack from "@mui/material/Stack";
import ToggleButton from "@mui/material/ToggleButton";
import ToggleButtonGroup from "@mui/material/ToggleButtonGroup";
import Typography from "@mui/material/Typography";
import NextLink from "next/link";
import { useRouter } from "next/navigation";
import { useEffect, useRef, useState, type FormEvent } from "react";

import { Button, Icon, TextField } from "@kampus/ui";

import { browserApi } from "../../api/browser";
import { explain } from "../../api/explain";
import { ApiError, isAbsent } from "../../api/problem";
import type { TotpSetup } from "../../api/types";
import { useI18n } from "../../i18n/I18nProvider";
import { takeFragment } from "../access/link-token";
import { AppKey } from "../account/AppKey";
import { RecoveryCodesDialog } from "../account/RecoveryCodesDialog";
import { Failure } from "../shell/Failure";
import { useRead } from "../shell/useRead";
import { AuthHeading } from "./AuthHeading";
import { PasswordField } from "./PasswordField";
import { ProviderButtons, type SignInOptions } from "./ProviderButtons";

/** What a sign-in answers. */
type Answer =
  | { readonly status: "signed_in" }
  | { readonly status: "second_factor_required"; readonly challenge: string; readonly methods: readonly string[] }
  | { readonly status: "confirm_link" };

/** A way of proving the second factor this form offers. */
type Method = "totp" | "email" | "recovery_code";

/** A pending sign-in that waits for its second factor; without a way to prove one, the account has none yet. */
interface Pending {
  readonly challenge: string;
  readonly methods: readonly Method[];
}

/** The ways of proving a second factor the account has that this form offers, plus its recovery codes. */
function methodsOf(kinds: readonly string[]): Method[] {
  const offered = kinds.filter((kind): kind is Method => kind === "totp" || kind === "email");
  return kinds.length > 0 ? [...offered, "recovery_code"] : [];
}

/** The props of `SignInForm`. */
export interface SignInFormProps {
  /** Why the person is asked to sign in again. */
  readonly notice?: { readonly text: string; readonly tone: "success" | "info" };
  /** Why the sign-in through a provider did not end well. */
  readonly refusal?: string;
  /** The other ways into the campus. */
  readonly options: SignInOptions;
}

/**
 * The form that signs a person in. A provider sends the browser back here with what is left to do in the fragment: a
 * second factor to prove, or a link between its identity and an account that whoever signs in now confirms.
 */
export function SignInForm({ notice, refusal, options }: SignInFormProps) {
  const { t } = useI18n();
  const router = useRouter();
  const [busy, setBusy] = useState(false);
  const [problem, setProblem] = useState("");
  const [pending, setPending] = useState<Pending | null>(null);
  const [link, setLink] = useState("");
  const taken = useRef(false);

  useEffect(() => {
    // Development runs this twice, and the address carries it only the first time.
    if (taken.current) return;
    taken.current = true;
    const left = takeFragment();
    if (left["challenge"]) setPending({ challenge: left["challenge"], methods: methodsOf((left["methods"] ?? "").split(",").filter(Boolean)) });
    if (left["link"]) setLink(left["link"]);
  }, []);

  const failed = (failure: unknown) => setProblem(isAbsent(failure) ? t("signin.failed") : (explain(t, failure, { "identity.sign_in_throttled": t("signin.throttled") }) ?? ""));

  function enter() {
    // The account takes the link from its own address, where the person confirms it.
    router.replace(link ? `/account?tab=access#link=${encodeURIComponent(link)}` : "/");
    router.refresh();
  }

  async function submit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    const form = new FormData(event.currentTarget);
    setBusy(true);
    setProblem("");
    try {
      const answer = await browserApi<Answer>("/identity/auth/sign-in", { method: "POST", body: { name: form.get("name"), password: form.get("password") } });
      if (answer.status === "second_factor_required") {
        setPending({ challenge: answer.challenge, methods: methodsOf(answer.methods) });
        setBusy(false);
      } else if (answer.status === "signed_in") {
        enter();
      } else {
        setProblem(t("error.generic"));
        setBusy(false);
      }
    } catch (failure) {
      failed(failure);
      setBusy(false);
    }
  }

  /** Goes back to the name and the password, and says why when the second factor did not pass. */
  function back(why = "") {
    setPending(null);
    setProblem(why);
  }

  if (pending) {
    const Step = pending.methods.length ? SecondFactor : SetUpFactor;
    return <Step pending={pending} onSignedIn={enter} onBack={back} />;
  }

  return (
    <>
      <AuthHeading title={t("signin.welcome")} lead={t("signin.lead")} />
      <Stack spacing={2.5} component="form" method="post" onSubmit={(event) => void submit(event)} aria-label={t("signin.title")}>
        {notice ? (
          <Alert severity={notice.tone} role="status">
            {notice.text}
          </Alert>
        ) : null}
        {link ? <Alert severity="info">{t("signin.link")}</Alert> : null}
        {refusal && !problem ? (
          <Alert severity="error" role="alert">
            {refusal}
          </Alert>
        ) : null}
        <TextField
          name="name"
          label={t("signin.name")}
          autoComplete="username"
          required
          autoFocus
          startAdornment={
            <InputAdornment position="start">
              <Icon name="person" size="small" />
            </InputAdornment>
          }
        />
        <PasswordField name="password" label={t("signin.password")} autoComplete="current-password" required withIcon />
        <Link component={NextLink} href="/recovery" variant="body2" sx={{ alignSelf: "flex-end", fontWeight: 600 }}>
          {t("signin.forgot")}
        </Link>
        {problem ? (
          <Alert severity="error" role="alert">
            {problem}
          </Alert>
        ) : null}
        <Button type="submit" variant="filled" size="large" busy={busy} fullWidth>
          {t("signin.submit")}
        </Button>
      </Stack>
      <ProviderButtons options={options} />
      <Stack direction="row" spacing={1} sx={{ alignItems: "center", justifyContent: "center", mt: 4, color: "text.secondary" }}>
        <Icon name="shield_person" size="small" />
        <Typography variant="caption">{t("signin.secure")}</Typography>
      </Stack>
    </>
  );
}

/** The props of the second step of a sign-in. */
interface StepProps {
  readonly pending: Pending;
  readonly onSignedIn: () => void;
  /** Goes back to the first step, with what the person reads there when this one ended badly. */
  readonly onBack: (why?: string) => void;
}

/** The second step of a sign-in: the code of a second factor. A wrong one ends the sign-in, which starts again. */
function SecondFactor({ pending, onSignedIn, onBack }: StepProps) {
  const { t } = useI18n();
  const [method, setMethod] = useState<Method | undefined>(pending.methods[0]);
  const [busy, setBusy] = useState(false);
  const [sending, setSending] = useState(false);
  const [sent, setSent] = useState(false);
  const [problem, setProblem] = useState("");

  async function sendCode() {
    setSending(true);
    setProblem("");
    try {
      await browserApi("/identity/auth/second-factor/email-code", { method: "POST", body: { challenge: pending.challenge } });
      setSent(true);
    } catch (failure) {
      setProblem(explain(t, failure) ?? "");
    } finally {
      setSending(false);
    }
  }

  async function verify(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!method) return;
    const code = String(new FormData(event.currentTarget).get("code") ?? "").trim();
    setBusy(true);
    setProblem("");
    try {
      await browserApi("/identity/auth/second-factor", { method: "POST", body: { challenge: pending.challenge, proof: { kind: method, code } } });
      onSignedIn();
    } catch (failure) {
      if (isAbsent(failure)) {
        onBack(t("factor.again"));
        return;
      }
      setProblem(explain(t, failure) ?? "");
      setBusy(false);
    }
  }

  return (
    <>
      <AuthHeading title={t("factor.title")} lead={t("factor.lead")} />
      {method ? (
        <Stack spacing={2.5} component="form" method="post" onSubmit={(event) => void verify(event)} aria-label={t("factor.title")}>
          {pending.methods.length > 1 ? (
            <ToggleButtonGroup
              exclusive
              fullWidth
              size="small"
              color="primary"
              value={method}
              aria-label={t("factor.method")}
              onChange={(_, value: Method | null) => {
                if (value) setMethod(value);
                setProblem("");
              }}
            >
              {pending.methods.map((m) => (
                <ToggleButton key={m} value={m} sx={{ textTransform: "none", fontWeight: 600 }}>
                  {t(`factor.method.${m}`)}
                </ToggleButton>
              ))}
            </ToggleButtonGroup>
          ) : null}
          {method === "email" ? (
            <Stack direction="row" spacing={1.5} sx={{ alignItems: "center" }}>
              <Button variant="tonal" icon="mail" busy={sending} onClick={() => void sendCode()}>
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
      ) : null}
      <Button variant="text" icon="arrow_back" onClick={() => onBack()} sx={{ mt: 2 }}>
        {t("auth.back")}
      </Button>
    </>
  );
}

/**
 * The second step for an account that must give a second factor and has none: it adds an authenticator app, whose code
 * ends the sign-in, and keeps its recovery codes.
 */
function SetUpFactor({ pending, onSignedIn, onBack }: StepProps) {
  const { t } = useI18n();
  const { data: setup, failure, again } = useRead<TotpSetup>("/identity/auth/second-factor/setup", (address) => browserApi(address, { method: "POST", body: { challenge: pending.challenge } }));
  const [busy, setBusy] = useState(false);
  const [problem, setProblem] = useState("");
  const [codes, setCodes] = useState<readonly string[] | null>(null);

  async function add(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!setup) return;
    const code = String(new FormData(event.currentTarget).get("code") ?? "").replace(/\s/g, "");
    const proof = { kind: "enrol_totp", label: t("factor.method.totp"), secret: setup.secret, code };
    setBusy(true);
    setProblem("");
    try {
      const { recovery_codes } = await browserApi<{ readonly recovery_codes: readonly string[] | null }>("/identity/auth/second-factor", { method: "POST", body: { challenge: pending.challenge, proof } });
      if (recovery_codes) setCodes(recovery_codes);
      else onSignedIn();
    } catch (failed) {
      if (failed instanceof ApiError && failed.code === "identity.totp_code_wrong") setProblem(t("totp.failed"));
      else if (isAbsent(failed)) onBack(t("factor.again"));
      else setProblem(explain(t, failed) ?? "");
      setBusy(false);
    }
  }

  return (
    <>
      <AuthHeading title={t("factor.setup")} lead={t("factor.setup.lead")} />
      {failure ? (
        <Failure error={failure as Error} onRetry={again} />
      ) : (
        <Stack spacing={2.5} component="form" method="post" onSubmit={(event) => void add(event)} aria-label={t("factor.setup")}>
          <Typography variant="body2">{t("totp.scan")}</Typography>
          <AppKey setup={setup} />
          <TextField name="code" label={t("totp.code")} autoComplete="one-time-code" inputMode="numeric" required error={problem || undefined} onChange={() => setProblem("")} />
          <Button type="submit" variant="filled" size="large" busy={busy} disabled={!setup} fullWidth>
            {t("factor.submit")}
          </Button>
        </Stack>
      )}
      <Button variant="text" icon="arrow_back" onClick={() => onBack()} sx={{ mt: 2 }}>
        {t("auth.back")}
      </Button>
      <RecoveryCodesDialog codes={codes} onClose={onSignedIn} />
    </>
  );
}
