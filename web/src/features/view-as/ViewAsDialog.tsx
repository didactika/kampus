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
 * Starts seeing a course or a category as one of its roles: the role is chosen among those the person may see it as,
 * or is the one of a participant, and what is seen starts at its page. The password is asked for when the sign-in is
 * not recent.
 */

import Typography from "@mui/material/Typography";
import { useRouter } from "next/navigation";
import { useState } from "react";

import { Loading, SelectField } from "@kampus/ui";

import { browserApi } from "../../api/browser";
import { explain } from "../../api/explain";
import type { ViewAs, ViewAsRole } from "../../api/types";
import { useI18n } from "../../i18n/I18nProvider";
import { StepUpProvider, useStepUp } from "../account/StepUp";
import { roleName } from "../admin/roles/words";
import { FormDialog } from "../shell/FormDialog";
import { useAction } from "../shell/useAction";
import { useRead } from "../shell/useRead";
import { tellTabs } from "./tabs";

/** The props of `ViewAsDialog`. */
export interface ViewAsDialogProps {
  readonly open: boolean;
  /** What is seen: its scope, its name and the page it is seen from. */
  readonly place: { readonly scope: string; readonly name: string; readonly home: string };
  /** The participant whose role it is seen as; the role is chosen without one. */
  readonly participant?: { readonly name: string; readonly role: ViewAsRole } | null;
  readonly onClose: () => void;
}

/** `<ViewAsDialog open={open} place={{ scope, name: course.full_name, home: courseHome(course.id) }} onClose={close} />` */
export function ViewAsDialog(props: ViewAsDialogProps) {
  return (
    <StepUpProvider>
      <Starting {...props} />
    </StepUpProvider>
  );
}

/** The form of the dialog. */
function Starting({ open, place, participant, onClose }: ViewAsDialogProps) {
  const { t } = useI18n();
  const router = useRouter();
  const guard = useStepUp();
  const { busy, run } = useAction({ words: { "access.view_as_open": t("viewas.open") } });
  const { data: roles, failure } = useRead<readonly ViewAsRole[]>(open && !participant ? `/access/scopes/${place.scope}/view-as` : null);
  const [chosen, choose] = useState("");
  // Most look at what those who learn see.
  const role = participant?.role.id ?? (chosen || (roles?.find((r) => r.template === "learner") ?? roles?.[0])?.id);

  const start = () =>
    run(async () => {
      await guard(() => browserApi<ViewAs>(`/access/scopes/${place.scope}/view-as`, { method: "POST", body: { role } }));
      tellTabs();
      onClose();
      router.push(place.home);
      router.refresh();
    });

  return (
    <FormDialog open={open} title={t("viewas.title", { place: place.name })} submit={t("viewas.start")} icon="visibility" busy={busy} ready={Boolean(role)} maxWidth="xs" onSubmit={() => void start()} onClose={onClose}>
      {participant ? (
        <Typography>{t("viewas.participant", { name: participant.name, role: roleName(t, participant.role) })}</Typography>
      ) : failure ? (
        <Typography color="error">{explain(t, failure)}</Typography>
      ) : !roles ? (
        <Loading label={t("loading")} />
      ) : roles.length ? (
        <SelectField label={t("viewas.role")} value={role ?? ""} onChange={choose} options={roles.map((r) => ({ value: r.id, label: roleName(t, r) }))} />
      ) : (
        <Typography>{t("viewas.none")}</Typography>
      )}
      <Typography variant="body2" color="text.secondary">
        {t("viewas.lead")}
      </Typography>
    </FormDialog>
  );
}
