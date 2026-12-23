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

/** The pending requests to join a course: each with who asked, through which way and what they wrote, approved or rejected. */

import Stack from "@mui/material/Stack";
import Typography from "@mui/material/Typography";
import { Button, RowList, Row, SectionCard } from "@kampus/ui";

import { browserApi } from "../../../api/browser";
import { useI18n } from "../../../i18n/I18nProvider";
import { useAction } from "../../shell/useAction";
import type { InstanceView, RequestView } from "./types";

/** `<RequestsTab requests={requests} instances={instances} />` */
export function RequestsTab({ requests, instances }: { readonly requests: readonly RequestView[]; readonly instances: readonly InstanceView[] }) {
  const { t, relative } = useI18n();
  const { busy, run } = useAction({ refresh: true });
  const instanceName = new Map(instances.map((i) => [i.id, i.name]));

  const decide = (request: RequestView, approve: boolean) =>
    run(() => browserApi(`/enrol/enrolment-requests/${request.id}/decision`, { method: "PUT", body: { approve, reason: null } }), { done: approve ? t("participants.request.approved") : t("participants.request.rejected") });

  return (
    <SectionCard title={t("participants.requests")} lead={t("participants.requests.lead")}>
      {requests.length ? (
        <RowList label={t("participants.requests")}>
          {requests.map((request) => (
            <Row
              key={request.id}
              icon="mark_email_unread"
              title={request.name || request.account}
              meta={
                <span suppressHydrationWarning>
                  {[instanceName.get(request.instance), relative(request.created_at), request.message].filter(Boolean).join(" · ")}
                </span>
              }
              actions={
                <Stack direction="row" spacing={0.5}>
                  <Button variant="tonal" size="small" icon="check" busy={busy} onClick={() => void decide(request, true)}>
                    {t("participants.request.approve")}
                  </Button>
                  <Button variant="text" size="small" tone="danger" icon="close" busy={busy} onClick={() => void decide(request, false)}>
                    {t("participants.request.reject")}
                  </Button>
                </Stack>
              }
            />
          ))}
        </RowList>
      ) : (
        <Typography color="text.secondary">{t("participants.requests.none")}</Typography>
      )}
    </SectionCard>
  );
}
