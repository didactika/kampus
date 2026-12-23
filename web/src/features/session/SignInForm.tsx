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
 * The sign-in: the name and the password first, then a second factor when the account has one, or the first one set up
 * when it must have it and does not. One clear message when something is not right, and always a way to go on.
 */

import Alert from "@mui/material/Alert";
import InputAdornment from "@mui/material/InputAdornment";
import Link from "@mui/material/Link";
import Stack from "@mui/material/Stack";
import Typography from "@mui/material/Typography";
import NextLink from "next/link";
import { useRouter } from "next/navigation";
import { useEffect, useRef, useState, type FormEvent } from "react";

import { Button, Icon, TextField } from "@kampus/ui";

import { browserApi } from "../../api/browser";
import { explain } from "../../api/explain";
import { isAbsent } from "../../api/problem";
import { useI18n } from "../../i18n/I18nProvider";
import { takeFragment } from "../access/link-token";
import { RecoveryCodesDialog } from "../account/RecoveryCodesDialog";
import { newTotp, type TotpSetup } from "../account/totp";
import { AuthHeading } from "./AuthHeading";
import { neededBy, type Needed } from "./methods";
import { PasswordField } from "./PasswordField";
import { ProveFactor } from "./ProveFactor";
import { ProviderButtons, type SignInOptions } from "./ProviderButtons";
import { SetUpFactor } from "./SetUpFactor";

/** What a sign-in answers. */
type Answer =
  | { readonly status: "signed_in" }
  | { readonly status: "second_factor_required"; readonly challenge: string; readonly methods: readonly string[] }
  | { readonly status: "confirm_link"; readonly link: string };

/** A pending sign-in that waits for its second factor. */
interface Pending {
  readonly challenge: string;
  readonly needed: Needed;
  /** The name the person signed in with; empty when they came from a provider. */
  readonly name: string;
}

/** The props of `SignInForm`. */
export interface SignInFormProps {
  /** Why the person is asked to sign in again. */
  readonly notice?: string;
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
  const [name, setName] = useState("");
  const [codes, setCodes] = useState<readonly string[] | null>(null);
  const taken = useRef(false);
  /** The secret offered to each name: whoever scanned it and mistook the code does not have to scan another. */
  const offered = useRef(new Map<string, TotpSetup>());

  useEffect(() => {
    // Development runs this twice, and the address carries it only the first time.
    if (taken.current) return;
    taken.current = true;
    const left = takeFragment();
    if (left["challenge"]) setPending({ challenge: left["challenge"], needed: neededBy((left["methods"] ?? "").split(",")), name: "" });
    if (left["link"]) setLink(left["link"]);
  }, []);

  const failed = (failure: unknown) => setProblem(isAbsent(failure) ? t("signin.failed") : (explain(t, failure, { "identity.sign_in_throttled": t("signin.throttled") }) ?? ""));

  function enter() {
    // The account takes the link from its own address, where the person confirms it.
    router.replace(link ? `/account?tab=access#link=${encodeURIComponent(link)}` : "/");
    router.refresh();
  }

  function signedIn(first: readonly string[] | null) {
    if (first?.length) setCodes(first);
    else enter();
  }

  function setupOf(who: string): TotpSetup {
    const known = offered.current.get(who) ?? newTotp(who || window.location.hostname);
    offered.current.set(who, known);
    return known;
  }

  async function submit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    const form = new FormData(event.currentTarget);
    const who = String(form.get("name") ?? "").trim();
    setName(who);
    setBusy(true);
    setProblem("");
    try {
      const answer = await browserApi<Answer>("/identity/auth/sign-in", { method: "POST", body: { name: who, password: form.get("password") } });
      if (answer.status === "second_factor_required") {
        setPending({ challenge: answer.challenge, needed: neededBy(answer.methods), name: who });
        setBusy(false);
      } else if (answer.status === "signed_in") {
        enter();
      } else {
        setLink(answer.link);
        setBusy(false);
      }
    } catch (failure) {
      failed(failure);
      setBusy(false);
    }
  }

  if (codes) return <RecoveryCodesDialog codes={codes} onClose={enter} />;
  if (pending) {
    const ended = (why = "") => {
      setPending(null);
      setProblem(why);
    };
    const step = { challenge: pending.challenge, onSignedIn: signedIn, onEnded: ended };
    return (
      <>
        {pending.needed.kind === "set_up" ? <SetUpFactor {...step} setup={setupOf(pending.name)} /> : <ProveFactor {...step} methods={pending.needed.methods} />}
        <Button variant="text" icon="arrow_back" onClick={() => ended()} sx={{ mt: 2 }}>
          {t("auth.back")}
        </Button>
      </>
    );
  }

  return (
    <>
      <AuthHeading title={t("signin.welcome")} lead={t("signin.lead")} />
      <Stack spacing={2.5} component="form" method="post" onSubmit={(event) => void submit(event)} aria-label={t("signin.title")}>
        {notice ? (
          <Alert severity="success" role="status">
            {notice}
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
          defaultValue={name}
          autoFocus={!name}
          startAdornment={
            <InputAdornment position="start">
              <Icon name="person" size="small" />
            </InputAdornment>
          }
        />
        <PasswordField name="password" label={t("signin.password")} autoComplete="current-password" required withIcon autoFocus={Boolean(name)} />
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
