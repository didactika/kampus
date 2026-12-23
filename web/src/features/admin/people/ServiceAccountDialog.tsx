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

/** Creates a service account, for an integration that signs in with API tokens only, and opens it to issue its first. */

import { useState } from "react";

import { TextField } from "@kampus/ui";

import { browserApi } from "../../../api/browser";
import { useI18n } from "../../../i18n/I18nProvider";
import { FormDialog } from "../../shell/FormDialog";
import { useAction } from "../../shell/useAction";

/** `<ServiceAccountDialog campus={campus} open={open} onClose={close} onDone={(id) => go(id)} />` */
export function ServiceAccountDialog({ campus, open, onClose, onDone }: { readonly campus: string; readonly open: boolean; readonly onClose: () => void; readonly onDone: (id: string) => void }) {
  const { t } = useI18n();
  const { busy, run, problems, forget } = useAction({ otherwise: t("admin.people.service.failed") });
  const [username, setUsername] = useState("");

  const create = () =>
    run(
      async () => {
        const made = await browserApi<{ readonly id: string }>(`/identity/campuses/${campus}/service-accounts`, { method: "POST", body: { username: username.trim() } });
        setUsername("");
        onDone(made.id);
      },
      { done: t("admin.people.service.created") },
    );

  return (
    <FormDialog open={open} title={t("admin.people.service")} lead={t("admin.people.service.lead")} submit={t("admin.people.service.create")} icon="smart_toy" busy={busy} maxWidth="xs" ready={Boolean(username.trim())} onSubmit={() => void create()} onClose={onClose}>
      <TextField label={t("admin.people.service.username")} hint={t("admin.people.service.username.hint")} required autoFocus width="medium" value={username} error={problems["username"]} onChange={(event) => (forget("username"), setUsername(event.target.value))} />
    </FormDialog>
  );
}
