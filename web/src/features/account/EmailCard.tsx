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
 * The email of the account and its change: the new address is typed, proved with the password when the sign-in is old,
 * and stays pending until its owner follows the link sent to it.
 */

import Alert from "@mui/material/Alert";
import Stack from "@mui/material/Stack";
import Typography from "@mui/material/Typography";
import { useState } from "react";

import { Button, SectionCard, StatusBadge, TextField } from "@kampus/ui";

import { browserApi } from "../../api/browser";
import type { Me } from "../../api/types";
import { useI18n } from "../../i18n/I18nProvider";
import { FormDialog } from "../shell/FormDialog";
import { useAction } from "../shell/useAction";
import { useStepUp } from "./StepUp";

/** `<EmailCard account={account} />` */
export function EmailCard({ account }: { readonly account: Me }) {
  const { t } = useI18n();
  const guard = useStepUp();
  const { busy, run, problems, forget } = useAction({ refresh: true });
  const [email, setEmail] = useState<string | null>(null);
  const typed = email?.trim() ?? "";

  const change = () =>
    run(
      async () => {
        await guard(() => browserApi("/identity/me/email", { method: "POST", body: { email: typed } }));
        setEmail(null);
      },
      { done: t("account.email.sent"), words: { "identity.account_exists": t("account.email.taken") } },
    );

  return (
    <SectionCard
      icon="mail"
      title={t("account.email")}
      lead={t("account.email.lead")}
      actions={
        <Button variant="outlined" icon="edit" onClick={() => setEmail("")}>
          {t("account.email.change")}
        </Button>
      }
    >
      <Stack spacing={1.5}>
        <Stack direction="row" spacing={1} sx={{ alignItems: "center", flexWrap: "wrap", rowGap: 0.5 }}>
          <Typography sx={{ overflowWrap: "anywhere" }}>{account.email ?? t("account.email.none")}</Typography>
          {account.email ? <StatusBadge label={account.email_verified_at ? t("account.email.confirmed") : t("account.email.unconfirmed")} tone={account.email_verified_at ? "success" : "warning"} /> : null}
        </Stack>
        {account.pending_email ? <Alert severity="info">{t("account.email.pending", { email: account.pending_email })}</Alert> : null}
      </Stack>
      <FormDialog
        open={email !== null}
        title={t("account.email.change")}
        lead={t("account.email.change.lead")}
        submit={t("account.email.send")}
        icon="send"
        maxWidth="xs"
        busy={busy}
        ready={typed.includes("@") && typed.toLowerCase() !== account.email}
        onSubmit={() => void change()}
        onClose={() => setEmail(null)}
      >
        <TextField label={t("account.email.new")} type="email" autoComplete="email" required autoFocus value={email ?? ""} error={problems["email"]} onChange={(event) => (forget("email"), setEmail(event.target.value))} />
      </FormDialog>
    </SectionCard>
  );
}
