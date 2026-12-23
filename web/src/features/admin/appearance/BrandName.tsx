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

/** The name a campus goes by, at the head of its pages and of its mail, saved apart from its pictures. */

import Stack from "@mui/material/Stack";
import { useRouter } from "next/navigation";
import { useEffect, useState } from "react";

import { Button, TextField, useToast } from "@kampus/ui";

import { browserApi } from "../../../api/browser";
import type { ScopeSetting } from "../../../api/types";
import { useI18n } from "../../../i18n/I18nProvider";

/** `<BrandName scope={campus} />` */
export function BrandName({ scope }: { readonly scope: string }) {
  const { t } = useI18n();
  const toast = useToast();
  const router = useRouter();
  const [setting, setSetting] = useState<ScopeSetting | null>(null);
  const [draft, setDraft] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const path = `/settings/scopes/${scope}/customise.name`;

  useEffect(() => {
    let current = true;
    browserApi<ScopeSetting>(path)
      .then((found) => current && setSetting(found))
      .catch(() => current && setSetting(null));
    return () => {
      current = false;
    };
  }, [path]);

  if (!setting) return null;
  const kept = typeof setting.value === "string" ? setting.value : "";
  const name = draft ?? kept;

  async function save() {
    if (!setting) return;
    setBusy(true);
    try {
      setSetting(await browserApi<ScopeSetting>(path, { method: "PUT", headers: { "If-Match": `"${setting.version}"` }, body: { value: name.trim(), locked: setting.locked } }));
      setDraft(null);
      toast(t("admin.brand.name.saved"), "success");
      router.refresh();
    } catch {
      toast(t("error.generic"), "danger");
    } finally {
      setBusy(false);
    }
  }

  return (
    <Stack
      component="form"
      direction={{ xs: "column", sm: "row" }}
      spacing={1.5}
      sx={{ alignItems: { sm: "flex-end" } }}
      onSubmit={(event) => {
        event.preventDefault();
        void save();
      }}
    >
      <TextField label={t("customise.name")} width="long" value={name} inputProps={{ maxLength: 80 }} onChange={(event) => setDraft(event.target.value)} />
      <Button type="submit" variant="outlined" icon="save" busy={busy} disabled={name.trim() === kept || !name.trim()} sx={{ flexShrink: 0, alignSelf: { xs: "flex-start", sm: "auto" } }}>
        {t("admin.brand.name.save")}
      </Button>
    </Stack>
  );
}
