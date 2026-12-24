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

/** How a plugin failed in the last days, the last time first: what it was doing, how it failed and what whoever makes it needs to know. */

import Stack from "@mui/material/Stack";

import { Row, RowList, SectionCard } from "@kampus/ui";

import type { PluginFailurePage } from "../../../api/types";
import { useI18n } from "../../../i18n/I18nProvider";
import { usePagedRead } from "../../lists/usePagedRead";
import { EmptyState } from "../../shell/EmptyState";
import { Failure } from "../../shell/Failure";
import { Technical } from "../system/Technical";
import { failuresAddress } from "./addresses";
import { duringName, failureName } from "./words";

/** The props of `PluginFailures`. */
export interface PluginFailuresProps {
  /** The plugin. */
  readonly component: string;
  /** The first page, and where the server read it. */
  readonly address: string;
  readonly page: PluginFailurePage;
}

/** `<PluginFailures component="local_minutes" address={address} page={page} />` */
export function PluginFailures({ component, address, page: first }: PluginFailuresProps) {
  const { t, relative, date } = useI18n();
  const { page, reading, failure, again, pager } = usePagedRead<PluginFailurePage>(failuresAddress(component), { address, page: first });
  return (
    <SectionCard title={t("plugins.admin.tab.failures")} lead={t("plugins.admin.failures.lead")}>
      {failure ? <Failure error={failure as Error} onRetry={again} /> : null}
      <div aria-busy={reading}>
        {page.items.length ? (
          <RowList label={t("plugins.admin.tab.failures")}>
            {page.items.map((one) => (
              <Row
                key={one.id}
                title={failureName(t, one.kind)}
                meta={
                  <Stack spacing={0.25}>
                    <span>
                      {duringName(t, one.during)} · {t("plugins.admin.version", { version: one.version })} ·{" "}
                      <time dateTime={one.at} title={date(one.at)} suppressHydrationWarning>
                        {relative(one.at)}
                      </time>
                    </span>
                    {one.detail ? <Technical label={t("plugins.admin.detail")} text={one.detail} /> : null}
                  </Stack>
                }
              />
            ))}
          </RowList>
        ) : (
          <EmptyState icon="check_circle" message={t("plugins.admin.failures.none")} />
        )}
      </div>
      {pager}
    </SectionCard>
  );
}
