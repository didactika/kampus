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
 * What a role gives that its template does not, and the other way round, read when the dialog opens; the role takes the
 * values of the template once whoever reads them says so, and only if it is still the role that was compared.
 */

import Stack from "@mui/material/Stack";
import Typography from "@mui/material/Typography";
import { useEffect, useState } from "react";

import { Button, ConfirmDialog, Loading, Row, RowList } from "@kampus/ui";

import { browserApi, versioned } from "../../../api/browser";
import type { RoleDifference, RoleView } from "../../../api/types";
import { useI18n } from "../../../i18n/I18nProvider";
import { useAction } from "../../shell/useAction";
import { type Choice, permissionName, roleName, valueName } from "./words";

/** `<RoleTemplate role={role} />`: a button that opens the comparison. */
export function RoleTemplate({ role }: { readonly role: RoleView }) {
  const { t } = useI18n();
  const { busy, run } = useAction({ refresh: true, stale: t("admin.roles.conflict") });
  const [open, setOpen] = useState(false);
  const [found, setFound] = useState<readonly RoleDifference[] | null>(null);

  useEffect(() => {
    if (!open) return;
    let left = false;
    setFound(null);
    void run(
      async () => {
        const differences = await browserApi<RoleDifference[]>(`/access/roles/${role.id}/template-differences`);
        if (!left) setFound(differences);
      },
      { refresh: false },
    ).then((read) => !read && !left && setOpen(false));
    return () => {
      left = true;
    };
  }, [open, role.id, role.version, run]);

  const reset = () =>
    run(() => browserApi(`/access/roles/${role.id}/reset`, { method: "POST", headers: versioned(role.version) }).then(() => setOpen(false)), { done: t("admin.roles.reset.done") });
  const name = (value: string | null | undefined) => valueName(t, (value as Choice | null | undefined) ?? "none");
  return (
    <>
      <Button variant="outlined" icon="restart_alt" onClick={() => setOpen(true)}>
        {t("admin.roles.compare")}
      </Button>
      <ConfirmDialog
        open={open}
        title={t("admin.roles.compare.title", { template: roleName(t, { short_name: role.template }) })}
        confirmLabel={t("admin.roles.reset")}
        cancelLabel={t("action.cancel")}
        tone="primary"
        busy={busy}
        ready={Boolean(found?.length)}
        onConfirm={() => void reset()}
        onClose={() => setOpen(false)}
      >
        {found === null ? (
          <Loading label={t("loading")} />
        ) : found.length ? (
          <Stack spacing={1.5}>
            <Typography variant="body2">{t("admin.roles.compare.lead")}</Typography>
            <RowList label={t("admin.roles.compare")}>
              {found.map((one) => (
                <Row key={one.permission} title={permissionName(t, one.permission)} meta={t("admin.roles.compare.row", { now: name(one.role), then: name(one.template) })} />
              ))}
            </RowList>
          </Stack>
        ) : (
          <Typography variant="body2">{t("admin.roles.compare.same")}</Typography>
        )}
      </ConfirmDialog>
    </>
  );
}
