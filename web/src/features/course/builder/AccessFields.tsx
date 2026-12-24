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

/** Who may open an activity, or a whole section with everything in it: read when it shows, and written by what holds it. */

import Typography from "@mui/material/Typography";

import { Loading } from "@kampus/ui";

import { useI18n } from "../../../i18n/I18nProvider";
import { Failure } from "../../shell/Failure";
import { type Read, useRead } from "../../shell/useRead";
import { ConditionsEditor, type Referable } from "./ConditionsEditor";
import { type Access, accessOf, type Conditions } from "./conditions";

/** What shows until something is read, or when it could not be. */
export function Unread({ read }: { readonly read: Read<unknown> }) {
  const { t } = useI18n();
  return read.failure ? <Failure error={read.failure as Error} onRetry={read.again} /> : <Loading label={t("loading")} />;
}

/** The props of `AccessFields`. */
export interface AccessFieldsProps {
  /** Where its conditions are read; nothing is read for null. */
  readonly address: string | null;
  /** What it is for, said above the conditions. */
  readonly lead: string;
  /** What was changed, or null while it is as the course has it. */
  readonly access: Access | null;
  readonly refer: Referable;
  readonly onChange: (access: Access) => void;
}

/** `<AccessFields address={`/activities/sections/${id}/conditions`} lead="…" access={access} refer={refer} onChange={setAccess} />` */
export function AccessFields({ address, lead, access, refer, onChange }: AccessFieldsProps) {
  const read = useRead<Conditions | null>(address);
  const shown = access ?? (read.data === undefined ? null : accessOf(read.data));
  return (
    <>
      <Typography variant="body2" color="text.secondary">
        {lead}
      </Typography>
      {shown ? <ConditionsEditor listed={shown.listed} shown={shown.shown} refer={refer} onChange={(listed) => onChange({ ...shown, listed })} onShown={(visible) => onChange({ ...shown, shown: visible })} /> : <Unread read={read} />}
    </>
  );
}
