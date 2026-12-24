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

/** The features of the campus, each turned on or off at once or left as it is by default, with where its value comes from. */

import Box from "@mui/material/Box";
import Stack from "@mui/material/Stack";
import Switch from "@mui/material/Switch";
import Typography from "@mui/material/Typography";
import { useState } from "react";

import { Button, SectionCard, StatusBadge } from "@kampus/ui";

import { browserApi } from "../../../api/browser";
import { useI18n } from "../../../i18n/I18nProvider";
import { PageHeader } from "../../shell/PageHeader";
import { useAction } from "../../shell/useAction";

/** A feature as the server answers it. */
export interface FlagView {
  readonly code: string;
  readonly enabled: boolean;
  readonly origin: { readonly from: string; readonly scope?: string; readonly locked?: boolean };
}

/** `<FeaturesEditor scope={campus} flags={flags} />` */
export function FeaturesEditor({ scope, flags }: { readonly scope: string; readonly flags: readonly FlagView[] }) {
  const { t, or } = useI18n();
  const { run } = useAction({ refresh: true });
  const [busy, setBusy] = useState<string | null>(null);

  /** Turns a feature on or off, or takes back what the campus said of it. */
  async function set(flag: FlagView, enabled: boolean | null) {
    const address = `/customise/scopes/${scope}/flags/${encodeURIComponent(flag.code)}`;
    setBusy(flag.code);
    if (enabled === null) await run(() => browserApi(address, { method: "DELETE" }), { done: t("admin.features.reset.done") });
    else await run(() => browserApi(address, { method: "PUT", body: { enabled, locked: false } }), { done: enabled ? t("admin.features.on") : t("admin.features.off") });
    setBusy(null);
  }

  return (
    <Stack spacing={2.5}>
      <PageHeader title={t("admin.page.features")} lead={t("admin.page.features.lead")} />
      <SectionCard title={t("admin.features.list")}>
        {flags.map((flag) => {
          const held = flag.origin.from === "scope" && flag.origin.scope !== scope && flag.origin.locked;
          const own = flag.origin.from === "scope" && flag.origin.scope === scope;
          const name = or(`${flag.code}.flag`, flag.code);
          return (
            <Box key={flag.code} sx={{ display: "flex", alignItems: "center", gap: 2, py: 1.75, "& + &": { borderTop: 1, borderColor: "divider" } }}>
              <Box sx={{ flex: 1, minInlineSize: 0 }}>
                <Typography variant="subtitle1" sx={{ fontWeight: 600 }} id={`flag-${flag.code}`}>
                  {name}
                </Typography>
                <Typography variant="body2" color="text.secondary">
                  {or(`${flag.code}.flag.hint`, "")}
                </Typography>
                {held ? <StatusBadge label={t("admin.locked.above")} tone="warning" /> : null}
              </Box>
              {own ? (
                <Button variant="text" size="small" icon="restart_alt" aria-label={t("admin.features.reset.of", { name })} disabled={busy === flag.code} onClick={() => void set(flag, null)}>
                  {t("admin.features.reset")}
                </Button>
              ) : null}
              <Switch checked={flag.enabled} disabled={Boolean(held) || busy === flag.code} onChange={(event) => void set(flag, event.target.checked)} slotProps={{ input: { "aria-labelledby": `flag-${flag.code}` } }} />
            </Box>
          );
        })}
      </SectionCard>
    </Stack>
  );
}
