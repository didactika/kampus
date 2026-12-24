/*
 * This file is part of local_loans, a plugin of Kampus.
 *
 * Converted from local_loans 1.2.0 (2026050102) with moodle2kampus on 2026-12-24, which changed it.
 *
 * Copyright 2026 Example Workshop <workshop@example.org>
 *
 * This program is free software: you can redistribute it and/or modify it under the terms of the
 * GNU General Public License as published by the Free Software Foundation, version 3 of
 * the License, or (at your option) any later version. It comes WITHOUT ANY WARRANTY; without even the implied
 * warranty of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the licence for more details:
 * <https://www.gnu.org/licenses/>.
 *
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

/** The things a course lends. */

import Link from "@mui/material/Link";
import List from "@mui/material/List";
import ListItem from "@mui/material/ListItem";
import NextLink from "next/link";
import Stack from "@mui/material/Stack";
import Typography from "@mui/material/Typography";

import { Icon, StatusBadge } from "@kampus/ui";
import { requestI18n } from "@kampus/web/host";
import { Actions } from "./Actions";

import type { ActionsData } from "./Actions";

/** What `Items` shows. */
export interface ItemsData extends ActionsData {
  readonly hasitems: boolean;
  readonly items: readonly ({ readonly code: string; readonly id: string; readonly name: string; readonly url: string; readonly visible: boolean })[];
}

/** The things a course lends. */
export async function Items({ data }: { readonly data: ItemsData }) {
  const { t } = await requestI18n();
  return (
    <Stack spacing={1}>
      <Typography variant="h3" component="h3">{t("local_loans.name")}</Typography>
      {data.hasitems ? (
        <>
          <List>
            {data.items.map((item) => (
              <ListItem key={item.id} sx={{ gap: 1 }}>
                <Link component={NextLink} href={item.url}>{item.name}</Link>
                <StatusBadge label={item.code} />
                {!item.visible ? (
                  <Icon name="visibility" size="small" />
                ) : null}
              </ListItem>
            ))}
          </List>
          <Actions data={data} />
        </>
      ) : null}
      {!data.hasitems ? (
        <Typography variant="body2" color="text.secondary">{t("local_loans.noitems")}</Typography>
      ) : null}
    </Stack>
  );
}
