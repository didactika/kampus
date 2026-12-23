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
 * The identity providers of the campus, such as the single sign-on of an institution: each with its issuer and how a
 * person signing in through it is linked to an account; a provider added in a dialog.
 */

import Stack from "@mui/material/Stack";
import Typography from "@mui/material/Typography";
import { useState } from "react";

import { Button, RowList, Row, SectionCard, SelectField, TextField } from "@kampus/ui";

import { browserApi } from "../../../api/browser";
import { useI18n } from "../../../i18n/I18nProvider";
import { FormDialog } from "../../shell/FormDialog";
import { PageHeader } from "../../shell/PageHeader";
import { useAction } from "../../shell/useAction";

/** A provider as the server answers it. */
export interface Provider {
  readonly id: string;
  readonly name: string;
  readonly issuer: string;
  readonly linking_policy: string;
}

/** How a person signing in through a provider is linked to an account. */
const POLICIES = ["subject_only", "verified_email", "confirm"] as const;

/** An empty form. */
const EMPTY = { name: "", issuer: "", client: "", client_secret: "", linking_policy: "verified_email" };

/** `<Providers campus={campus} providers={providers} />` */
export function Providers({ campus, providers }: { readonly campus: string; readonly providers: readonly Provider[] }) {
  const { t } = useI18n();
  const { busy, run, problems, forget } = useAction({ refresh: true, otherwise: t("admin.providers.failed") });
  const [open, setOpen] = useState(false);
  const [fields, setFields] = useState(EMPTY);
  const set = (field: keyof typeof fields, value: string) => {
    forget(field);
    setFields((current) => ({ ...current, [field]: value }));
  };

  const add = () =>
    run(
      async () => {
        await browserApi(`/identity/campuses/${campus}/identity-providers`, { method: "POST", body: { ...fields, name: fields.name.trim(), issuer: fields.issuer.trim(), client: fields.client.trim() } });
        setOpen(false);
        setFields(EMPTY);
      },
      { done: t("admin.providers.added") },
    );

  return (
    <Stack spacing={2.5}>
      <PageHeader
        title={t("admin.method.providers")}
        lead={t("admin.method.providers.lead")}
        back={{ href: "/admin/people/methods", label: t("admin.page.methods") }}
        actions={
          <Button variant="filled" icon="add" onClick={() => setOpen(true)}>
            {t("admin.providers.add")}
          </Button>
        }
      />
      <SectionCard title={t("admin.providers.list")}>
        {providers.length ? (
          <RowList label={t("admin.providers.list")}>
            {providers.map((provider) => (
              <Row key={provider.id} icon="key" title={provider.name} meta={[provider.issuer, t(`admin.providers.policy.${provider.linking_policy}`)].join(" · ")} />
            ))}
          </RowList>
        ) : (
          <Typography color="text.secondary">{t("admin.providers.none")}</Typography>
        )}
      </SectionCard>
      <FormDialog open={open} title={t("admin.providers.add")} submit={t("admin.providers.add")} icon="add" busy={busy} ready={Boolean(fields.name.trim()) && /^https?:\/\//.test(fields.issuer.trim()) && Boolean(fields.client.trim() && fields.client_secret)} onSubmit={() => void add()} onClose={() => setOpen(false)}>
        <TextField label={t("admin.providers.name")} hint={t("admin.providers.name.hint")} required autoFocus width="medium" value={fields.name} inputProps={{ maxLength: 60 }} error={problems["name"]} onChange={(event) => set("name", event.target.value)} />
        <TextField label={t("admin.providers.issuer")} hint={t("admin.providers.issuer.hint")} type="url" required value={fields.issuer} error={problems["issuer"]} onChange={(event) => set("issuer", event.target.value)} />
        <TextField label={t("admin.providers.client")} required width="long" value={fields.client} error={problems["client"]} onChange={(event) => set("client", event.target.value)} />
        <TextField label={t("admin.providers.secret")} type="password" required width="long" autoComplete="off" value={fields.client_secret} error={problems["client_secret"]} onChange={(event) => set("client_secret", event.target.value)} />
        <SelectField
          label={t("admin.providers.policy")}
          width="long"
          value={fields.linking_policy}
          onChange={(value) => set("linking_policy", value)}
          options={POLICIES.map((p) => ({ value: p, label: t(`admin.providers.policy.${p}`) }))}
        />
      </FormDialog>
    </Stack>
  );
}
