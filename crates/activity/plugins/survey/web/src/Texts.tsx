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
// @package   kampus-activity-survey
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

"use client";

/** What was written to a question, read when it is asked for and a page at a time. */

import List from "@mui/material/List";
import ListItem from "@mui/material/ListItem";
import ListItemText from "@mui/material/ListItemText";
import Stack from "@mui/material/Stack";
import { useState } from "react";

import { Button, Loading } from "@kampus/ui";
import { Failure, type Served, useI18n, usePagedRead } from "@kampus/web/host/client";
import { listAddress } from "@kampus/web/host/lists";

import type { Question, Writings } from "./survey";

/** Nothing read yet. */
const UNREAD: Served<Writings> = { address: "", page: { items: [], next: null, total: 0 } };

/** The props of `Texts`. */
export interface TextsProps {
  readonly module: string;
  readonly question: Question;
  /** The group whose answers show, or everybody's when empty. */
  readonly group: string;
  readonly disabled: boolean;
}

/** `<Texts module={id} question={question} group="" disabled={false} />` */
export function Texts({ disabled, ...props }: TextsProps) {
  const { t } = useI18n();
  const [open, setOpen] = useState(false);
  if (open) return <Written {...props} />;
  return (
    <Button variant="tonal" icon="notes" disabled={disabled} onClick={() => setOpen(true)} sx={{ alignSelf: "flex-start" }}>
      {t("activity_survey.texts")}
    </Button>
  );
}

/** The texts. */
function Written({ module, question, group }: Omit<TextsProps, "disabled">) {
  const { t } = useI18n();
  const { page, reading, failure, again, pager } = usePagedRead(listAddress(`/activity_survey/surveys/${module}/questions/${question.id}/texts`, { group }), UNREAD);
  return (
    <Stack spacing={1} aria-busy={reading}>
      {failure ? <Failure error={failure as Error} onRetry={again} /> : null}
      {page === UNREAD.page && reading ? <Loading label={t("activity_survey.reading")} /> : null}
      <List dense disablePadding aria-label={question.text}>
        {page.items.map((one) => (
          <ListItem key={one.id} disableGutters divider>
            <ListItemText primary={one.text} slotProps={{ primary: { sx: { whiteSpace: "pre-wrap", overflowWrap: "anywhere" } } }} />
          </ListItem>
        ))}
      </List>
      {pager}
    </Stack>
  );
}
