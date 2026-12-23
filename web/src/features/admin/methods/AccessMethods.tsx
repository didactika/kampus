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
 * The ways people join and sign in to the campus, each a card that says whether it is on and opens its own settings:
 * registration by email, invitations, identity providers, and guests (whose access is the one of the guest role).
 */

import Box from "@mui/material/Box";
import ButtonBase from "@mui/material/ButtonBase";
import Stack from "@mui/material/Stack";
import Typography from "@mui/material/Typography";
import Link from "next/link";

import { Icon, IconTile, StatusBadge } from "@kampus/ui";

import { useI18n } from "../../../i18n/I18nProvider";
import { PageHeader } from "../../shell/PageHeader";

/** An access method as its card shows it. */
export interface AccessMethod {
  readonly code: string;
  readonly icon: string;
  readonly href: string;
  /** On, off, or a count to say. */
  readonly state: { readonly tone: "success" | "neutral" | "info"; readonly label: string };
}

/** `<AccessMethods methods={methods} />` */
export function AccessMethods({ methods }: { readonly methods: readonly AccessMethod[] }) {
  const { t } = useI18n();
  return (
    <Stack spacing={2.5}>
      <PageHeader title={t("admin.page.methods")} lead={t("admin.page.methods.lead")} />
      <Box sx={{ display: "grid", gap: 1.5, gridTemplateColumns: { xs: "minmax(0, 1fr)", md: "repeat(2, minmax(0, 1fr))" } }}>
        {methods.map((method) => (
          <ButtonBase
            key={method.code}
            component={Link}
            href={method.href}
            sx={{
              display: "flex",
              justifyContent: "flex-start",
              alignItems: "flex-start",
              gap: 1.75,
              p: 2.25,
              border: 1,
              borderColor: "divider",
              borderRadius: "var(--k-shape-large)",
              bgcolor: "background.paper",
              textAlign: "start",
              "&:hover, &:focus-visible": { borderColor: "primary.main" },
            }}
          >
            <IconTile name={method.icon} />
            <Box sx={{ flex: 1, minInlineSize: 0 }}>
              <Stack direction="row" spacing={1} sx={{ alignItems: "center", flexWrap: "wrap" }}>
                <Typography variant="subtitle1" sx={{ fontWeight: 700 }}>
                  {t(`admin.method.${method.code}`)}
                </Typography>
                <StatusBadge label={method.state.label} tone={method.state.tone} />
              </Stack>
              <Typography variant="body2" color="text.secondary" sx={{ mt: 0.5 }}>
                {t(`admin.method.${method.code}.lead`)}
              </Typography>
            </Box>
            <Icon name="chevron_right" size="small" />
          </ButtonBase>
        ))}
      </Box>
    </Stack>
  );
}
