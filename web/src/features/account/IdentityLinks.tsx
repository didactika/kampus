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
 * The accounts of identity providers the person signs in with: those linked, each taken away on its own, and the
 * providers of the campus that can be linked. Linking goes through the provider, which sends the browser back here
 * with a sealed link in the address, and the person confirms it.
 */

import Stack from "@mui/material/Stack";
import Typography from "@mui/material/Typography";
import { useEffect, useRef, useState } from "react";

import type { Schema } from "@kampus/sdk";
import { Button, ConfirmDialog, Row, RowList, SectionCard } from "@kampus/ui";

import { browserApi } from "../../api/browser";
import { useI18n } from "../../i18n/I18nProvider";
import { takeFragment } from "../access/link-token";
import { useAction } from "../shell/useAction";
import { useStepUp } from "./StepUp";

/** An identity of a provider linked to the account. */
export type IdentityLink = Schema<"IdentityLink">;
/** A provider people sign in through. */
export type ProviderOption = Schema<"ProviderOption">;

/** The props of `IdentityLinks`. */
export interface IdentityLinksProps {
  readonly links: readonly IdentityLink[];
  readonly providers: readonly ProviderOption[];
}

/** `<IdentityLinks links={links} providers={providers} />` */
export function IdentityLinks({ links, providers }: IdentityLinksProps) {
  const { t, day, relative } = useI18n();
  const guard = useStepUp();
  const { busy, run } = useAction({ refresh: true });
  const [sealed, setSealed] = useState<string | null>(null);
  const [removing, setRemoving] = useState<IdentityLink | null>(null);
  const taken = useRef(false);

  useEffect(() => {
    // Development runs this twice, and the link is in the address only the first time.
    if (taken.current) return;
    taken.current = true;
    const link = takeFragment()["link"];
    if (link) setSealed(link);
  }, []);

  const confirm = () =>
    run(
      async () => {
        await guard(() => browserApi("/identity/me/identity-links", { method: "POST", body: { link: sealed } }));
        setSealed(null);
      },
      { done: t("account.links.added"), words: { "identity.external_identity_linked": t("account.links.taken"), "identity.oidc_flow_invalid": t("account.links.expired") } },
    );
  const remove = (link: IdentityLink) =>
    run(
      async () => {
        await guard(() => browserApi(`/identity/me/identity-links/${link.id}`, { method: "DELETE" }));
        setRemoving(null);
      },
      { done: t("account.links.removed"), words: { "identity.last_way_in": t("account.links.last") } },
    );

  return (
    <SectionCard icon="link" title={t("account.links")} lead={t("account.links.lead")}>
      <Stack spacing={2}>
        {links.length ? (
          <RowList label={t("account.links")}>
            {links.map((link) => (
              <Row
                key={link.id}
                icon="key"
                title={link.name}
                meta={
                  <Stack direction="row" spacing={1} sx={{ flexWrap: "wrap", rowGap: 0.5 }}>
                    {link.email ? <span>{link.email}</span> : null}
                    <span suppressHydrationWarning>{t("account.links.since", { day: day(link.linked_at) })}</span>
                    <span suppressHydrationWarning>{link.last_used_at ? t("account.links.used", { when: relative(link.last_used_at) }) : t("account.links.unused")}</span>
                  </Stack>
                }
                actions={
                  <Button variant="text" tone="danger" size="small" icon="link_off" aria-label={t("account.links.remove.of", { name: link.name })} onClick={() => setRemoving(link)}>
                    {t("account.links.remove")}
                  </Button>
                }
              />
            ))}
          </RowList>
        ) : (
          <Typography color="text.secondary">{t("account.links.none")}</Typography>
        )}
        {providers.length ? (
          <Stack direction="row" spacing={1} sx={{ flexWrap: "wrap", rowGap: 1 }}>
            {providers.map((provider) => (
              <Button key={provider.id} variant="outlined" icon="add_link" href={`/api/v1/identity/auth/oidc/${provider.id}/start?link=true`}>
                {t("account.links.add", { name: provider.name })}
              </Button>
            ))}
          </Stack>
        ) : null}
      </Stack>
      <ConfirmDialog open={sealed !== null} title={t("account.links.confirm")} confirmLabel={t("account.links.confirm")} cancelLabel={t("action.cancel")} busy={busy} onClose={() => setSealed(null)} onConfirm={() => void confirm()}>
        {t("account.links.confirm.lead")}
      </ConfirmDialog>
      <ConfirmDialog open={removing !== null} title={t("account.links.remove")} confirmLabel={t("account.links.remove")} cancelLabel={t("action.cancel")} tone="danger" busy={busy} onClose={() => setRemoving(null)} onConfirm={() => removing && void remove(removing)}>
        {removing ? t("account.links.remove.lead", { name: removing.name }) : null}
      </ConfirmDialog>
    </SectionCard>
  );
}
