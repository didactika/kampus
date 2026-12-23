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

/** How the person comes into the campus: their email, the identities of providers linked to the account, and the tokens they gave to applications. */

import Stack from "@mui/material/Stack";

import type { Me, PermissionInfo } from "../../api/types";
import { type TokenView, TokensOf } from "../admin/people/TokensOf";
import { EmailCard } from "./EmailCard";
import { type IdentityLink, IdentityLinks, type ProviderOption } from "./IdentityLinks";
import { StepUpProvider } from "./StepUp";

/** The props of `AccessPanel`. */
export interface AccessPanelProps {
  readonly account: Me;
  readonly links: readonly IdentityLink[];
  readonly providers: readonly ProviderOption[];
  readonly tokens: readonly TokenView[];
  /** What the person may do in the campus, which their tokens may carry. */
  readonly permissions: readonly PermissionInfo[];
}

/** `<AccessPanel account={account} links={links} providers={providers} tokens={tokens} permissions={permissions} />` */
export function AccessPanel({ account, links, providers, tokens, permissions }: AccessPanelProps) {
  return (
    <StepUpProvider>
      <Stack spacing={3}>
        <EmailCard account={account} />
        {links.length || providers.length ? <IdentityLinks links={links} providers={providers} /> : null}
        {permissions.length || tokens.length ? <TokensOf campus={account.campus} tokens={tokens} permissions={permissions} /> : null}
      </Stack>
    </StepUpProvider>
  );
}
