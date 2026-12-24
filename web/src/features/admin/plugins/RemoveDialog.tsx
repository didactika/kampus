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
// @package   web/src
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

"use client";

/** Removing a plugin with everything it keeps: what is lost is said, and its name is written again to go on. */

import Alert from "@mui/material/Alert";
import { useRouter } from "next/navigation";
import { useState } from "react";

import { TextField } from "@kampus/ui";

import { browserApi } from "../../../api/browser";
import type { PluginDetail } from "../../../api/types";
import { useI18n } from "../../../i18n/I18nProvider";
import { useStepUp } from "../../account/StepUp";
import { sizeText } from "../../files/upload";
import { FormDialog } from "../../shell/FormDialog";
import { useAction } from "../../shell/useAction";

/** The props of `RemoveDialog`. */
export interface RemoveDialogProps {
  readonly open: boolean;
  readonly plugin: PluginDetail;
  /** Its name, as the page tells it. */
  readonly name: string;
  readonly onClose: () => void;
}

/** `<RemoveDialog open={open} plugin={plugin} name="Minutes" onClose={close} />` */
export function RemoveDialog({ open, plugin, name, onClose }: RemoveDialogProps) {
  const { t, language, number } = useI18n();
  const router = useRouter();
  const guard = useStepUp();
  const { busy, run } = useAction({ words: { "plugins.busy": t("plugins.refused.busy") } });
  const [written, setWritten] = useState("");
  const same = (text: string) => text.trim().toLocaleLowerCase(language);

  const close = () => {
    setWritten("");
    onClose();
  };
  const remove = () =>
    run(
      async () => {
        const component = encodeURIComponent(plugin.component);
        await guard(() => browserApi(`/plugins/installations/${component}?confirm=${component}`, { method: "DELETE" }));
        close();
        if (plugin.kind === "installed") router.push("/admin/plugins");
      },
      { done: t("plugins.admin.removed", { name }), refresh: true },
    );

  return (
    <FormDialog open={open} title={t("plugins.admin.remove.title", { name })} submit={t("plugins.admin.remove")} icon="delete" busy={busy} ready={same(written) === same(name)} onSubmit={() => void remove()} onClose={close}>
      <Alert severity="warning">
        {plugin.tables.length || plugin.files
          ? t("plugins.admin.remove.lost", { size: sizeText(plugin.bytes, language), files: number(plugin.files) })
          : t("plugins.admin.remove.empty")}{" "}
        {t("plugins.admin.remove.forever")}
      </Alert>
      <TextField label={t("plugins.admin.remove.confirm", { name })} width="medium" autoComplete="off" value={written} onChange={(event) => setWritten(event.target.value)} />
    </FormDialog>
  );
}
