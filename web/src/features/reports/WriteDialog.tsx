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
 * A message to everybody a report lists, each apart: what is written goes to them as any other message, and none of them
 * is told which list they were in.
 */

import { useState } from "react";

import { TextField, useToast } from "@kampus/ui";

import { browserApi } from "../../api/browser";
import { useI18n } from "../../i18n/I18nProvider";
import { richOf } from "../messages/types";
import { FormDialog } from "../shell/FormDialog";
import { useAction } from "../shell/useAction";
import type { WrittenToMany } from "./types";

/** The most people one message goes to. */
const MOST = 500;

/** The props of `WriteDialog`. */
export interface WriteDialogProps {
  readonly open: boolean;
  /** Where the message is sent: the messages of the report. */
  readonly to: string;
  /** What the report is narrowed by. */
  readonly choices: Readonly<Record<string, string | number>>;
  /** How many people it lists, where that is known. */
  readonly people: number | null;
  readonly onClose: () => void;
}

/** `<WriteDialog open={writing} to={path} choices={choices} people={12} onClose={close} />` */
export function WriteDialog({ open, to, choices, people, onClose }: WriteDialogProps) {
  const { t } = useI18n();
  const toast = useToast();
  const [text, setText] = useState("");
  const { busy, run } = useAction({
    words: { "reports.too_many_people": t("reports.write.too_many", { most: MOST }), "notify.too_many_messages": t("reports.write.too_often") },
  });
  const send = () =>
    run(async () => {
      const { sent, left_out } = await browserApi<WrittenToMany>(to, { method: "POST", body: { choices, body: richOf(text) } });
      toast([t("reports.write.sent", { n: sent }), ...(left_out ? [t("reports.write.left_out", { n: left_out })] : [])].join(" "), sent ? "success" : "warning");
      setText("");
      onClose();
    });
  return (
    <FormDialog
      open={open}
      title={t("reports.write")}
      lead={people === null ? t("reports.write.lead.all") : t("reports.write.lead", { n: people })}
      submit={t("reports.write.send")}
      icon="send"
      busy={busy}
      ready={text.trim() !== ""}
      onSubmit={() => void send()}
      onClose={onClose}
    >
      <TextField label={t("reports.write.text")} multiline minRows={5} width="full" required value={text} onChange={(event) => setText(event.target.value)} />
    </FormDialog>
  );
}
