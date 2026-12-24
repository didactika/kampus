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
 * The second factors of somebody else, for whoever helps them: what they are, and a way to take them all away, with the
 * recovery codes, from a person who can no longer give them. It asks first, and for the password when the sign-in is
 * not recent.
 */

import { useState } from "react";

import { Button, ConfirmDialog, Row, RowList, SectionCard } from "@kampus/ui";

import { browserApi } from "../../../api/browser";
import type { SecondFactor } from "../../../api/types";
import { useI18n } from "../../../i18n/I18nProvider";
import { FACTOR_ICONS } from "../../account/factors";
import { StepUpProvider, useStepUp } from "../../account/StepUp";
import { EmptyState } from "../../shell/EmptyState";
import { useAction } from "../../shell/useAction";

/** The props of `FactorsOf`. */
export interface FactorsOfProps {
  readonly account: string;
  /** The name of the person. */
  readonly name: string;
  readonly factors: readonly SecondFactor[];
  /** Whether they may be taken away by who looks at them. */
  readonly resets: boolean;
}

/** `<FactorsOf account={account.id} name={name} factors={factors} resets />` */
export function FactorsOf(props: FactorsOfProps) {
  return (
    <StepUpProvider>
      <Factors {...props} />
    </StepUpProvider>
  );
}

/** The card. */
function Factors({ account, name, factors, resets }: FactorsOfProps) {
  const { t, date, relative } = useI18n();
  const guard = useStepUp();
  const [asking, setAsking] = useState(false);
  const { busy, run } = useAction({ refresh: true, words: { "identity.holds_more": t("admin.people.factors.more"), "identity.no_second_factor": t("admin.people.factors.gone") } });

  const reset = () =>
    run(
      async () => {
        await guard(() => browserApi(`/identity/accounts/${account}/second-factors`, { method: "DELETE" }));
        setAsking(false);
      },
      { done: t("admin.people.factors.reset.done") },
    );

  return (
    <SectionCard
      icon="shield"
      title={t("factors.title")}
      lead={t("admin.people.factors.lead")}
      actions={
        resets && factors.length ? (
          <Button variant="outlined" tone="danger" icon="delete" onClick={() => setAsking(true)}>
            {t("admin.people.factors.reset")}
          </Button>
        ) : undefined
      }
    >
      {factors.length ? (
        <RowList label={t("factors.title")}>
          {factors.map((factor) => (
            <Row
              key={factor.id}
              icon={FACTOR_ICONS[factor.kind] ?? "shield"}
              title={factor.label}
              meta={<span suppressHydrationWarning>{[t(`factor.method.${factor.kind}`), t("factors.since", { date: date(factor.created_at) }), factor.last_used_at ? t("factors.used", { date: relative(factor.last_used_at) }) : t("factors.unused")].join(" · ")}</span>}
            />
          ))}
        </RowList>
      ) : (
        <EmptyState compact icon="shield" message={t("admin.people.factors.empty")} />
      )}
      <ConfirmDialog
        open={asking}
        title={t("admin.people.factors.reset.title", { name })}
        confirmLabel={t("admin.people.factors.reset")}
        cancelLabel={t("action.cancel")}
        busy={busy}
        onConfirm={() => void reset()}
        onClose={() => setAsking(false)}
      >
        {t("admin.people.factors.reset.lead", { name })}
      </ConfirmDialog>
    </SectionCard>
  );
}
