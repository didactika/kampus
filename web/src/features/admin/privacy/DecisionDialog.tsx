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
 * The decision about a deletion: why it was asked for, what personal data it erases, the legal holds that would keep
 * it waiting, and approving it, which cannot be undone, or rejecting it with a reason the person reads.
 */

import Alert from "@mui/material/Alert";
import Stack from "@mui/material/Stack";
import Typography from "@mui/material/Typography";
import { useState } from "react";

import { Button, TextField } from "@kampus/ui";

import { browserApi } from "../../../api/browser";
import { useI18n } from "../../../i18n/I18nProvider";
import type { Hold, Named, PrivacyRequest } from "../../privacy/types";
import { FormDialog } from "../../shell/FormDialog";
import { useAction } from "../../shell/useAction";
import { useRead } from "../../shell/useRead";
import { categoryName } from "./category";

/** `<DecisionDialog request={request} onClose={close} />`: closed without a request. */
export function DecisionDialog({ request, onClose }: { readonly request: Named<PrivacyRequest> | null; readonly onClose: () => void }) {
  const { t, day } = useI18n();
  const { busy, run, problems, forget } = useAction({ refresh: true });
  const [reason, setReason] = useState("");
  const whole = useRead<PrivacyRequest>(request ? `/privacy/requests/${request.id}` : null);
  const holds = useRead<readonly Hold[]>(request ? `/privacy/accounts/${request.account}/holds` : null);

  const decide = (approve: boolean) =>
    request &&
    run(
      async () => {
        await browserApi(`/privacy/requests/${request.id}/decision`, { method: "POST", body: { approve, reason: approve ? null : reason.trim() } });
        setReason("");
        onClose();
      },
      { done: approve ? t("admin.privacy.approved") : t("admin.privacy.rejected"), words: { "privacy.request_not_waiting": t("admin.privacy.decided.already") } },
    );

  return (
    <FormDialog
      open={request !== null}
      title={t("admin.privacy.decide.title", { name: request?.name || t("messages.unnamed") })}
      lead={t("admin.privacy.decide.lead")}
      submit={t("admin.privacy.reject")}
      icon="block"
      busy={busy}
      ready={reason.trim().length > 0}
      onSubmit={() => void decide(false)}
      onClose={onClose}
      actions={
        <Button variant="text" tone="danger" icon="person_off" disabled={busy} onClick={() => void decide(true)}>
          {t("admin.privacy.approve")}
        </Button>
      }
    >
      {request?.reason ? (
        <Typography>
          <strong>{t("privacy.deletion.reason")}:</strong> {request.reason}
        </Typography>
      ) : null}
      {holds.data?.length ? (
        <Alert severity="warning">
          {t("admin.privacy.held.lead")}
          <Stack component="ul" sx={{ m: 0, mt: 0.5, pl: 2.5 }}>
            {holds.data.map((hold) => (
              <li key={hold.id} suppressHydrationWarning>
                {hold.reason}
                {hold.until ? ` (${t("privacy.until", { day: day(hold.until) })})` : ""}
              </li>
            ))}
          </Stack>
        </Alert>
      ) : null}
      {whole.data?.items.length ? (
        <div>
          <Typography variant="subtitle2" component="h3">
            {t("admin.privacy.erases")}
          </Typography>
          <Stack component="ul" sx={{ m: 0, pl: 2.5 }}>
            {whole.data.items.map((item) => (
              <Typography key={item.category} component="li" variant="body2">
                {categoryName(t, item.category)}
              </Typography>
            ))}
          </Stack>
        </div>
      ) : null}
      <TextField label={t("admin.privacy.reject.reason")} hint={t("admin.privacy.reject.hint")} multiline minRows={2} value={reason} inputProps={{ maxLength: 2000 }} error={problems["reason"]} onChange={(event) => (forget("reason"), setReason(event.target.value))} />
    </FormDialog>
  );
}
