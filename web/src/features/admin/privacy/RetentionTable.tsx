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

/** How long each category of personal data is kept after an account is deleted: a number of days, or erased with the account. */

import Box from "@mui/material/Box";
import Stack from "@mui/material/Stack";
import Table from "@mui/material/Table";
import TableBody from "@mui/material/TableBody";
import TableCell from "@mui/material/TableCell";
import TableHead from "@mui/material/TableHead";
import TableRow from "@mui/material/TableRow";
import { useState } from "react";

import { Button, SectionCard, TextField } from "@kampus/ui";

import { browserApi } from "../../../api/browser";
import { useI18n } from "../../../i18n/I18nProvider";
import type { Retention } from "../../privacy/types";
import { useAction } from "../../shell/useAction";
import { categoryName } from "./category";

/** One category with the days it is kept, saved on its own. */
function Category({ retention }: { readonly retention: Retention }) {
  const { t } = useI18n();
  const { busy, run, problems, forget } = useAction({ refresh: true });
  const kept = retention.keep_days === null ? "" : String(retention.keep_days);
  const [days, setDays] = useState(kept);
  const name = categoryName(t, retention.category, retention.purpose);
  const save = () => run(() => browserApi(`/privacy/retention/${retention.category}`, { method: "PUT", body: { keep_days: days === "" ? null : Number(days) } }), { done: t("admin.privacy.retention.saved") });
  return (
    <TableRow hover>
      <TableCell component="th" scope="row">
        {name}
      </TableCell>
      <TableCell>
        <Stack
          component="form"
          direction="row"
          spacing={1}
          sx={{ alignItems: "flex-end" }}
          onSubmit={(event) => {
            event.preventDefault();
            void save();
          }}
        >
          <TextField label={t("admin.privacy.retention.days")} width="number" type="number" inputProps={{ min: 1, max: 36500, "aria-label": t("admin.privacy.retention.days.of", { name }) }} placeholder={t("admin.privacy.retention.none")} value={days} error={problems["keep_days"]} onChange={(event) => (forget("keep_days"), setDays(event.target.value))} />
          <Button type="submit" variant="text" icon="save" busy={busy} disabled={days === kept} sx={{ flexShrink: 0 }}>
            {t("admin.privacy.retention.save")}
          </Button>
        </Stack>
      </TableCell>
    </TableRow>
  );
}

/** `<RetentionTable retention={retention} />` */
export function RetentionTable({ retention }: { readonly retention: readonly Retention[] }) {
  const { t } = useI18n();
  return (
    <SectionCard icon="schedule" title={t("admin.privacy.retention")} lead={t("admin.privacy.retention.lead")}>
      <Box sx={{ overflowX: "auto" }}>
        <Table size="small">
          <TableHead>
            <TableRow>
              <TableCell scope="col">{t("admin.privacy.retention.category")}</TableCell>
              <TableCell scope="col">{t("admin.privacy.retention.kept")}</TableCell>
            </TableRow>
          </TableHead>
          <TableBody>
            {retention.map((one) => (
              <Category key={`${one.category}:${one.keep_days}`} retention={one} />
            ))}
          </TableBody>
        </Table>
      </Box>
    </SectionCard>
  );
}
