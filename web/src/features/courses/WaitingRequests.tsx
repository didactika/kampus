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

/** The places in courses a person asked for and nobody has decided yet, each withdrawn from here. */

import Link from "@mui/material/Link";
import NextLink from "next/link";

import { Button, Row, RowList, SectionCard } from "@kampus/ui";

import { browserApi } from "../../api/browser";
import type { OwnRequest } from "../../api/types";
import { useI18n } from "../../i18n/I18nProvider";
import { useAction } from "../shell/useAction";

/** `<WaitingRequests requests={requests} />`: nothing when there are none. */
export function WaitingRequests({ requests }: { readonly requests: readonly OwnRequest[] }) {
  const { t, relative } = useI18n();
  const { busy, run } = useAction({ refresh: true });
  if (requests.length === 0) return null;
  return (
    <SectionCard icon="schedule" title={t("courses.waiting")} lead={t("courses.waiting.lead")}>
      <RowList label={t("courses.waiting")}>
        {requests.map((request) => (
          <Row
            key={request.id}
            icon="school"
            title={<Link component={NextLink} href={`/courses/${request.course}`}>{request.course_name}</Link>}
            meta={request.created_at ? <span suppressHydrationWarning>{t("courses.waiting.since", { when: relative(request.created_at) })}</span> : undefined}
            actions={
              <Button
                variant="text"
                size="small"
                disabled={busy}
                aria-label={t("courses.waiting.withdraw", { name: request.course_name })}
                onClick={() => void run(() => browserApi(`/enrol/enrolment-requests/${request.id}`, { method: "DELETE" }), { done: t("door.withdrawn") })}
              >
                {t("door.withdraw")}
              </Button>
            }
          />
        ))}
      </RowList>
    </SectionCard>
  );
}
