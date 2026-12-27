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

/** Whether the person is told among those who are online in their courses. */

import FormControlLabel from "@mui/material/FormControlLabel";
import Switch from "@mui/material/Switch";
import { useState } from "react";

import { SectionCard } from "@kampus/ui";

import { browserApi } from "../../api/browser";
import { useI18n } from "../../i18n/I18nProvider";
import { useAction } from "../shell/useAction";

/** The preference it changes. */
const SHOWN_ONLINE = "activities.shown_online";

/** `<ShownOnline shown={true} />` */
export function ShownOnline({ shown }: { readonly shown: boolean }) {
  const { t } = useI18n();
  const { busy, run } = useAction();
  const [on, setOn] = useState(shown);
  const choose = (next: boolean) =>
    run(async () => {
      await browserApi("/users/me/preferences", { method: "PATCH", body: { [SHOWN_ONLINE]: next } });
      setOn(next);
    });
  return (
    <SectionCard icon="visibility" title={t("privacy.online")} lead={t("privacy.online.lead")}>
      <FormControlLabel control={<Switch checked={on} disabled={busy} onChange={(event) => void choose(event.target.checked)} />} label={t("privacy.online.show")} />
    </SectionCard>
  );
}
