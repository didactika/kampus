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
 * The API tokens of a service account: each with its name, what it may do, when it expires and was last used, and a
 * way to revoke it; a new token is issued in a dialog with the permissions it carries in the campus, and its secret is
 * shown once, to copy.
 */

import Alert from "@mui/material/Alert";
import Dialog from "@mui/material/Dialog";
import DialogActions from "@mui/material/DialogActions";
import DialogContent from "@mui/material/DialogContent";
import DialogTitle from "@mui/material/DialogTitle";
import Stack from "@mui/material/Stack";
import Typography from "@mui/material/Typography";
import { useRouter } from "next/navigation";
import { useState } from "react";

import { Button, ConfirmDialog, MultiSelectField, RowList, Row, SectionCard, StatusBadge, TextField, useToast } from "@kampus/ui";

import { browserApi } from "../../../api/browser";
import type { PermissionInfo } from "../../../api/types";
import { useI18n } from "../../../i18n/I18nProvider";
import { moduleName } from "../names";
import { permissionName } from "../roles/words";

/** A token as the server lists it. */
export interface TokenView {
  readonly id: string;
  readonly name: string;
  readonly prefix: string;
  readonly created_at: string;
  readonly expires_at: string;
  readonly last_used_at: string | null;
  readonly revoked_at: string | null;
  readonly scopes: readonly { readonly permission: string; readonly scope: string }[];
}

/** How many days a new token lasts unless chosen otherwise. */
const DAYS = 90;

/** The day a number of days from now, as a date field takes it. */
function daysFromNow(days: number): string {
  return new Date(Date.now() + days * 86_400_000).toISOString().slice(0, 10);
}

/** `<TokensOf campus={campus} account={id} tokens={tokens} permissions={permissions} />` */
export function TokensOf({ campus, account, tokens, permissions }: { readonly campus: string; readonly account: string; readonly tokens: readonly TokenView[]; readonly permissions: readonly PermissionInfo[] }) {
  const { t, day, relative } = useI18n();
  const router = useRouter();
  const toast = useToast();
  const [open, setOpen] = useState(false);
  const [busy, setBusy] = useState(false);
  const [draft, setDraft] = useState({ name: "", permissions: [] as string[], expires: daysFromNow(DAYS) });
  const [secret, setSecret] = useState<string | null>(null);
  const [revoking, setRevoking] = useState<TokenView | null>(null);

  async function issue() {
    setBusy(true);
    try {
      const made = await browserApi<{ readonly token: string }>(`/identity/accounts/${account}/tokens`, {
        method: "POST",
        body: { name: draft.name.trim(), scopes: draft.permissions.map((permission) => ({ permission, scope: campus })), expires_at: new Date(`${draft.expires}T23:59:59Z`).toISOString() },
      });
      setOpen(false);
      setSecret(made.token);
      setDraft({ name: "", permissions: [], expires: daysFromNow(DAYS) });
      router.refresh();
    } catch {
      toast(t("admin.tokens.failed"), "danger");
    } finally {
      setBusy(false);
    }
  }

  async function revoke(token: TokenView) {
    setBusy(true);
    try {
      await browserApi(`/identity/tokens/${token.id}`, { method: "DELETE" });
      toast(t("admin.tokens.revoked"), "success");
      router.refresh();
    } catch {
      toast(t("error.generic"), "danger");
    } finally {
      setBusy(false);
      setRevoking(null);
    }
  }

  async function copy() {
    if (!secret) return;
    try {
      await navigator.clipboard.writeText(secret);
      toast(t("admin.tokens.copied"), "success");
    } catch {
      toast(t("error.generic"), "danger");
    }
  }

  const options = [...permissions]
    .sort((a, b) => moduleName(t, a.module).localeCompare(moduleName(t, b.module)) || permissionName(t, a.code).localeCompare(permissionName(t, b.code)))
    .map((p) => ({ value: p.code, label: permissionName(t, p.code), group: moduleName(t, p.module) }));

  return (
    <SectionCard
      icon="key"
      title={t("admin.tokens.title")}
      lead={t("admin.tokens.lead")}
      actions={
        <Button variant="filled" icon="add" onClick={() => setOpen(true)}>
          {t("admin.tokens.issue")}
        </Button>
      }
    >
      {tokens.length ? (
        <RowList label={t("admin.tokens.title")}>
          {tokens.map((token) => {
            const ended = token.revoked_at !== null || new Date(token.expires_at).getTime() < Date.now();
            return (
              <Row
                key={token.id}
                icon="key"
                title={token.name}
                meta={
                  <Stack direction="row" spacing={1} sx={{ alignItems: "center", flexWrap: "wrap", rowGap: 0.5 }}>
                    <span>{`${token.prefix}…`}</span>
                    <span>{t("admin.tokens.carries", { n: token.scopes.length })}</span>
                    <span suppressHydrationWarning>{token.last_used_at ? t("admin.tokens.used", { when: relative(token.last_used_at) }) : t("admin.tokens.unused")}</span>
                    {token.revoked_at ? <StatusBadge label={t("admin.tokens.state.revoked")} tone="neutral" /> : ended ? <StatusBadge label={t("admin.tokens.state.expired")} tone="warning" /> : <StatusBadge label={t("admin.tokens.until", { day: day(token.expires_at) })} tone="success" />}
                  </Stack>
                }
                actions={
                  ended ? undefined : (
                    <Button variant="text" tone="danger" size="small" icon="block" onClick={() => setRevoking(token)}>
                      {t("admin.tokens.revoke")}
                    </Button>
                  )
                }
              />
            );
          })}
        </RowList>
      ) : (
        <Typography color="text.secondary">{t("admin.tokens.none")}</Typography>
      )}
      <Dialog open={open} onClose={() => setOpen(false)} fullWidth maxWidth="sm">
        <DialogTitle>{t("admin.tokens.issue")}</DialogTitle>
        <DialogContent>
          <Stack spacing={2} sx={{ pt: 1 }}>
            <TextField label={t("admin.tokens.name")} hint={t("admin.tokens.name.hint")} required autoFocus width="medium" value={draft.name} onChange={(event) => setDraft({ ...draft, name: event.target.value })} />
            <MultiSelectField
              label={t("admin.tokens.permissions")}
              hint={t("admin.tokens.permissions.hint")}
              options={options}
              value={draft.permissions}
              onChange={(chosen) => setDraft({ ...draft, permissions: chosen })}
              placeholder={t("admin.tokens.permissions.search")}
              noMatch={t("admin.tokens.permissions.none")}
            />
            <TextField label={t("admin.tokens.expires")} type="date" width="short" value={draft.expires} onChange={(event) => setDraft({ ...draft, expires: event.target.value })} />
          </Stack>
        </DialogContent>
        <DialogActions>
          <Button variant="text" onClick={() => setOpen(false)}>
            {t("changes.discard")}
          </Button>
          <Button variant="filled" icon="key" busy={busy} disabled={!draft.name.trim() || !draft.permissions.length || !draft.expires} onClick={() => void issue()}>
            {t("admin.tokens.issue")}
          </Button>
        </DialogActions>
      </Dialog>
      <Dialog open={secret !== null} onClose={() => setSecret(null)} fullWidth maxWidth="sm">
        <DialogTitle>{t("admin.tokens.secret.title")}</DialogTitle>
        <DialogContent>
          <Stack spacing={2}>
            <Alert severity="warning">{t("admin.tokens.secret.lead")}</Alert>
            <Typography component="code" sx={{ fontFamily: "monospace", wordBreak: "break-all", p: 1.5, borderRadius: 2, bgcolor: "action.hover" }}>
              {secret}
            </Typography>
          </Stack>
        </DialogContent>
        <DialogActions>
          <Button variant="outlined" icon="content_copy" onClick={() => void copy()}>
            {t("admin.tokens.copy")}
          </Button>
          <Button variant="filled" onClick={() => setSecret(null)}>
            {t("admin.tokens.secret.done")}
          </Button>
        </DialogActions>
      </Dialog>
      <ConfirmDialog
        open={revoking !== null}
        title={t("admin.tokens.revoke.title", { name: revoking?.name ?? "" })}
        confirmLabel={t("admin.tokens.revoke")}
        cancelLabel={t("changes.discard")}
        tone="danger"
        busy={busy}
        onConfirm={() => revoking && void revoke(revoking)}
        onClose={() => setRevoking(null)}
      >
        {t("admin.tokens.revoke.lead")}
      </ConfirmDialog>
    </SectionCard>
  );
}
