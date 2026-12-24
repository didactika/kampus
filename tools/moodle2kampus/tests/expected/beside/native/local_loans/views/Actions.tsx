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

/** What can be done with the things a course lends. */

import Stack from "@mui/material/Stack";

import { Button } from "@kampus/ui";
import { requestI18n } from "@kampus/web/host";
import { RichText } from "@kampus/web/host/client";

/** What `Actions` shows. */
export interface ActionsData {
  readonly help: string;
}

/** What can be done with the things a course lends. */
export async function Actions({ data }: { readonly data: ActionsData }) {
  const { t } = await requestI18n();
  return (
    <Stack spacing={2}>
      <Button variant="filled" disabled>
        {/* Left to do: what the button "lend" does, in a component of the browser with `useAction`. */}
        {t("local_loans.manage.permission")}
      </Button>
      <RichText html={data.help} />
    </Stack>
  );
}
