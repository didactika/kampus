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

/** A policy of the campus read whole, in a dialog. */

import Dialog from "@mui/material/Dialog";
import DialogActions from "@mui/material/DialogActions";
import DialogContent from "@mui/material/DialogContent";
import DialogTitle from "@mui/material/DialogTitle";
import { useRef } from "react";

import { Button } from "@kampus/ui";

import { useI18n } from "../../i18n/I18nProvider";
import { RichText } from "../editor/RichText";

/** `<PolicyDialog policy={policy} onClose={close} />`: closed without a policy. */
export function PolicyDialog({ policy, onClose }: { readonly policy: { readonly title: string; readonly body: string } | null; readonly onClose: () => void }) {
  const { t } = useI18n();
  const last = useRef(policy);
  if (policy) last.current = policy;
  const shown = last.current;
  return (
    <Dialog open={policy !== null} onClose={onClose} fullWidth maxWidth="md" scroll="paper">
      <DialogTitle>{shown?.title}</DialogTitle>
      <DialogContent dividers tabIndex={0}>
        <RichText html={shown?.body ?? ""} />
      </DialogContent>
      <DialogActions>
        <Button variant="text" onClick={onClose}>
          {t("action.close")}
        </Button>
      </DialogActions>
    </Dialog>
  );
}
