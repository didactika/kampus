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

/** The end of a role the campus made, asked first: who holds it keeps it from ending, and so does a course that uses it. */

import Typography from "@mui/material/Typography";
import { useRouter } from "next/navigation";
import { useState } from "react";

import { Button, ConfirmDialog } from "@kampus/ui";

import { browserApi, versioned } from "../../../api/browser";
import type { RoleView } from "../../../api/types";
import { useI18n } from "../../../i18n/I18nProvider";
import { useAction } from "../../shell/useAction";
import { roleName } from "./words";

/** `<DeleteRole role={role} />`: a button that asks, and goes back to the roles once it is deleted. */
export function DeleteRole({ role }: { readonly role: RoleView }) {
  const { t } = useI18n();
  const router = useRouter();
  const [open, setOpen] = useState(false);
  const { busy, run } = useAction({
    stale: t("admin.roles.conflict"),
    words: { "access.role_has_grants": t("admin.roles.delete.held"), "access.role_in_use": t("admin.roles.delete.used") },
  });
  const remove = () =>
    run(
      async () => {
        await browserApi(`/access/roles/${role.id}`, { method: "DELETE", headers: versioned(role.version) });
        router.push("/admin/roles");
      },
      { done: t("admin.roles.deleted") },
    ).then(() => setOpen(false));
  return (
    <>
      <Button variant="text" tone="danger" icon="delete" onClick={() => setOpen(true)}>
        {t("admin.roles.delete")}
      </Button>
      <ConfirmDialog open={open} title={t("admin.roles.delete.title", { role: roleName(t, role) })} confirmLabel={t("admin.roles.delete")} cancelLabel={t("action.cancel")} busy={busy} onConfirm={() => void remove()} onClose={() => setOpen(false)}>
        <Typography variant="body2">{t("admin.roles.delete.lead")}</Typography>
      </ConfirmDialog>
    </>
  );
}
