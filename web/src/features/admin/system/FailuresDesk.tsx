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
 * The reactions of the platform to what happens in the campus that could not be done, however many times they were
 * tried: what happened, which part of the platform had to react, and the way to do it again, one or all of them.
 */

import Stack from "@mui/material/Stack";
import { useRouter } from "next/navigation";
import { useState } from "react";

import { Button, ConfirmDialog, PillSelect, Row, RowList, SectionCard, StatusBadge, useToast } from "@kampus/ui";

import { browserApi } from "../../../api/browser";
import type { DeliveryPage } from "../../../api/types";
import { useI18n } from "../../../i18n/I18nProvider";
import { componentName } from "../../../i18n/names";
import { useAddress } from "../../lists/useAddress";
import { usePagedRead } from "../../lists/usePagedRead";
import { EmptyState } from "../../shell/EmptyState";
import { Failure } from "../../shell/Failure";
import { useAction } from "../../shell/useAction";
import { deliveriesAddress, type DeliveriesAsked, DELIVERY_STATES, FAILED } from "./tasks";
import { Technical } from "./Technical";
import { eventName } from "./words";

/** The props of `FailuresDesk`. */
export interface FailuresDeskProps {
  /** The first page, and where the server read it. */
  readonly address: string;
  readonly first: DeliveryPage;
}

/** `<FailuresDesk address={address} first={page} />` */
export function FailuresDesk({ address, first }: FailuresDeskProps) {
  const { t, relative } = useI18n();
  const toast = useToast();
  const router = useRouter();
  const [asked, change] = useAddress<keyof DeliveriesAsked>(FAILED);
  const { page, reading, failure, again, pager } = usePagedRead<DeliveryPage>(deliveriesAddress(asked), { address, page: first });
  const { busy, run } = useAction({ words: { "events.delivery_not_dead": t("admin.failures.changed"), "events.delivery_not_found": t("admin.failures.changed") } });
  const [all, setAll] = useState(false);
  const failed = asked.state === "dead";

  const retry = (path: string) =>
    void run(async () => {
      const { deliveries: n } = await browserApi<{ readonly deliveries: number }>(path, { method: "POST" });
      toast(t("admin.failures.retried", { n }), "success");
    }).then(() => {
      // Refused, it is no longer as it shows either.
      setAll(false);
      router.refresh();
    });

  return (
    <SectionCard
      icon="error"
      title={t("admin.failures.title")}
      lead={t("admin.failures.lead")}
      actions={
        failed ? (
          <Button variant="outlined" icon="refresh" disabled={!page.items.length} onClick={() => setAll(true)}>
            {t("admin.failures.retry.all")}
          </Button>
        ) : undefined
      }
    >
      <Stack spacing={2}>
        <div>
          <PillSelect label={t("admin.failures.state")} icon="filter_list" value={asked.state} onChange={(state) => change({ state })} options={DELIVERY_STATES.map((state) => ({ value: state, label: t(`admin.failures.state.${state}`) }))} />
        </div>
        {failure ? <Failure error={failure as Error} onRetry={again} /> : null}
        <div aria-busy={reading}>
          {page.items.length ? (
            <RowList label={t("admin.failures.title")}>
              {page.items.map((delivery) => (
                <Row
                  key={`${delivery.listener_id}/${delivery.event}`}
                  title={eventName(t, delivery.code)}
                  meta={
                    <Stack spacing={0.5}>
                      <Stack direction="row" spacing={1} useFlexGap sx={{ alignItems: "center", flexWrap: "wrap", rowGap: 0.5 }}>
                        <span>{t("admin.failures.reacts", { module: componentName(t, delivery.module) })}</span>
                        <span suppressHydrationWarning>{relative(delivery.occurred_at)}</span>
                        {delivery.attempts > 0 ? <span>{t("admin.failures.attempts", { n: delivery.attempts })}</span> : null}
                        {delivery.paused ? <StatusBadge label={t("admin.failures.paused")} tone="warning" /> : null}
                      </Stack>
                      {delivery.last_error ? <Technical label={t("admin.system.detail")} text={delivery.last_error} /> : null}
                    </Stack>
                  }
                  actions={
                    delivery.state === "dead" ? (
                      <Button
                        variant="outlined"
                        size="small"
                        busy={busy}
                        aria-label={t("admin.failures.retry.of", { name: eventName(t, delivery.code), module: componentName(t, delivery.module) })}
                        onClick={() => retry(`/events/deliveries/${delivery.listener_id}/${delivery.event}/retry`)}
                      >
                        {t("admin.failures.retry")}
                      </Button>
                    ) : undefined
                  }
                />
              ))}
            </RowList>
          ) : (
            <EmptyState icon="check_circle" message={t(failed ? "admin.failures.none" : "admin.failures.none.pending")} />
          )}
        </div>
        {pager}
      </Stack>
      <ConfirmDialog open={all} title={t("admin.failures.retry.all")} confirmLabel={t("admin.failures.retry.all")} cancelLabel={t("action.cancel")} tone="primary" busy={busy} onClose={() => setAll(false)} onConfirm={() => retry("/events/deliveries/retry")}>
        {t("admin.failures.retry.all.lead")}
      </ConfirmDialog>
    </SectionCard>
  );
}
