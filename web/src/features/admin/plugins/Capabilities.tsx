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
// @package   web/src
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

"use client";

/** What a plugin may do in the campus, or asks to: each in plain words with its risk and why its publisher says it needs it. */

import Stack from "@mui/material/Stack";

import { Row, RowList, StatusBadge } from "@kampus/ui";

import type { PluginAsked } from "../../../api/types";
import { useI18n } from "../../../i18n/I18nProvider";
import { capabilityWords, RISK_TONES } from "./words";

/** The props of `Capabilities`. */
export interface CapabilitiesProps {
  readonly label: string;
  readonly asked: readonly PluginAsked[];
  /** Whether what the version before did not have is marked. */
  readonly compared?: boolean;
}

/** `<Capabilities label="What it may do" asked={plugin.granted} />` */
export function Capabilities({ label, asked, compared = false }: CapabilitiesProps) {
  const { t } = useI18n();
  return (
    <RowList label={label}>
      {asked.map(({ capability, risk, because, granted }) => {
        const { name, about } = capabilityWords(t, capability);
        return (
          <Row
            key={capability}
            icon={risk === "high" ? "warning" : "check"}
            tone={risk === "high" ? "warning" : "primary"}
            title={name}
            meta={
              <Stack spacing={0.25}>
                <span>{about}</span>
                {because ? <span>{t("plugins.admin.because", { why: because })}</span> : null}
              </Stack>
            }
            actions={
              <>
                {compared && !granted ? <StatusBadge label={t("plugins.admin.new")} tone="info" /> : null}
                <StatusBadge label={t(`plugins.risk.${risk}`)} tone={RISK_TONES[risk]} />
              </>
            }
          />
        );
      })}
    </RowList>
  );
}
