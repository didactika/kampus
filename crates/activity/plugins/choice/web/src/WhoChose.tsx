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
// @package   kampus-activity-choice
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

"use client";

/** Those who chose an option, by name and a page at a time, in a dialog. */

import Dialog from "@mui/material/Dialog";
import DialogActions from "@mui/material/DialogActions";
import DialogContent from "@mui/material/DialogContent";
import DialogTitle from "@mui/material/DialogTitle";
import List from "@mui/material/List";
import ListItem from "@mui/material/ListItem";
import ListItemText from "@mui/material/ListItemText";
import Stack from "@mui/material/Stack";
import Typography from "@mui/material/Typography";
import { useRef, useState } from "react";

import type { Schema } from "@kampus/sdk";
import { Button, Loading, ScrollRegion, TextField } from "@kampus/ui";
import { Failure, type Served, usePagedRead, useI18n, useSettled } from "@kampus/web/host/client";
import { listAddress } from "@kampus/web/host/lists";

import type { Option } from "./choice";

/** A page of those who chose an option. */
type Choosers = Schema<"ActivityChoiceChoosers">;

/** Nothing read yet: the dialog reads its first page when it opens. */
const UNREAD: Served<Choosers> = { address: "", page: { items: [], next: null, total: 0 } };

/** The props of `WhoChose`. */
export interface WhoChoseProps {
  readonly module: string;
  /** The option, or nothing while it is closed. */
  readonly option: Option | null;
  readonly onClose: () => void;
}

/** `<WhoChose module={id} option={option} onClose={close} />` */
export function WhoChose({ module, option, onClose }: WhoChoseProps) {
  const { t } = useI18n();
  // It keeps what it shows while it closes.
  const last = useRef(option);
  if (option) last.current = option;
  return (
    <Dialog open={option !== null} onClose={onClose} fullWidth maxWidth="xs">
      <DialogTitle sx={{ overflowWrap: "anywhere" }}>{last.current?.text}</DialogTitle>
      <DialogContent>{last.current ? <Names key={last.current.id} module={module} option={last.current} /> : null}</DialogContent>
      <DialogActions>
        <Button variant="filled" onClick={onClose}>
          {t("activity_choice.close")}
        </Button>
      </DialogActions>
    </Dialog>
  );
}

/** Their names, with a search. */
function Names({ module, option }: { readonly module: string; readonly option: Option }) {
  const { t } = useI18n();
  const [search, setSearch] = useState("");
  const { page, reading, failure, again, pager } = usePagedRead(listAddress(`/activity_choice/choices/${module}/options/${option.id}/people`, { search: useSettled(search) }), UNREAD);
  return (
    <Stack spacing={1.5} sx={{ pt: 1 }}>
      <TextField label={t("activity_choice.search")} type="search" value={search} onChange={(event) => setSearch(event.target.value)} />
      {failure ? <Failure error={failure as Error} onRetry={again} /> : null}
      {page === UNREAD.page && reading ? <Loading label={t("activity_choice.reading")} /> : null}
      <ScrollRegion label={t("activity_choice.who.of", { name: option.text })} busy={reading}>
        <List dense disablePadding>
          {page.items.map((person) => (
            <ListItem key={person.account} disableGutters>
              <ListItemText primary={person.name} />
            </ListItem>
          ))}
        </List>
      </ScrollRegion>
      {page.total === 0 && !reading && !failure ? <Typography color="text.secondary">{t("activity_choice.none.found")}</Typography> : null}
      {pager}
    </Stack>
  );
}
