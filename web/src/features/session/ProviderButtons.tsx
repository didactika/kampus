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

/** The other ways into the campus, under the form that signs in: the providers of the campus, and creating an account where visitors may. */

import Divider from "@mui/material/Divider";
import Link from "@mui/material/Link";
import Stack from "@mui/material/Stack";
import Typography from "@mui/material/Typography";
import NextLink from "next/link";

import type { Schema } from "@kampus/sdk";
import { Button } from "@kampus/ui";

import { useI18n } from "../../i18n/I18nProvider";

/** How people come into the campus. */
export type SignInOptions = Schema<"SignInOptions">;

/** `<ProviderButtons options={options} />` */
export function ProviderButtons({ options }: { readonly options: SignInOptions }) {
  const { t } = useI18n();
  return (
    <>
      {options.providers.length ? (
        <Stack spacing={1.5} sx={{ mt: 3 }}>
          <Divider>
            <Typography variant="caption" color="text.secondary">
              {t("signin.or")}
            </Typography>
          </Divider>
          {options.providers.map((provider) => (
            <Button key={provider.id} variant="outlined" size="large" icon="login" fullWidth href={`/api/v1/identity/auth/oidc/${provider.id}/start`}>
              {t("signin.with", { name: provider.name })}
            </Button>
          ))}
        </Stack>
      ) : null}
      {options.self_sign_up ? (
        <Typography variant="body2" sx={{ mt: 3, textAlign: "center" }}>
          {t("signin.new")}{" "}
          <Link component={NextLink} href="/sign-up" sx={{ fontWeight: 600 }}>
            {t("signup.title")}
          </Link>
        </Typography>
      ) : null}
    </>
  );
}
