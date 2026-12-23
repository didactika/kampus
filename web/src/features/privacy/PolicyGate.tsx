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
 * What a person must accept before going on: each policy of the campus they have not accepted in its latest version,
 * read whole, one after another. Whoever does not accept them may sign out.
 */

import Box from "@mui/material/Box";
import Paper from "@mui/material/Paper";
import Stack from "@mui/material/Stack";
import Typography from "@mui/material/Typography";
import { useEffect, useRef, useState } from "react";

import { Button } from "@kampus/ui";

import { browserApi } from "../../api/browser";
import { useI18n } from "../../i18n/I18nProvider";
import { RichText } from "../editor/RichText";
import { useAction } from "../shell/useAction";
import type { Policy } from "./types";

/** `<PolicyGate policies={pending} />` */
export function PolicyGate({ policies }: { readonly policies: readonly Policy[] }) {
  const { t } = useI18n();
  const { busy, run } = useAction({ refresh: true });
  const [accepted, setAccepted] = useState<readonly string[]>([]);
  const left = policies.filter((policy) => !accepted.includes(policy.id));
  const policy = left[0];
  const heading = useRef<HTMLHeadingElement>(null);
  useEffect(() => heading.current?.focus(), [policy?.id]);
  if (!policy) return null;

  // One published while it was being read is refused, and the page brings the new one.
  const accept = () =>
    run(async () => {
      await browserApi(`/privacy/policies/${encodeURIComponent(policy.code)}/acceptance`, { method: "POST", body: { version: policy.version } });
      setAccepted((known) => [...known, policy.id]);
    });
  const leave = () =>
    run(async () => {
      await browserApi("/identity/auth/sign-out", { method: "POST" });
      window.location.assign("/sign-in");
    });

  return (
    <Paper component="section" variant="outlined" aria-labelledby="policy-title" sx={{ maxInlineSize: 820, mx: "auto", p: { xs: 2.5, md: 4 }, borderRadius: "var(--k-shape-large)" }}>
      <Typography variant="body2" color="text.secondary">
        {t("privacy.gate.lead", { n: left.length })}
      </Typography>
      <Typography ref={heading} id="policy-title" component="h1" variant="h2" tabIndex={-1} sx={{ my: 1.5, outline: "none" }}>
        {policy.title}
      </Typography>
      <Box tabIndex={0} role="region" aria-labelledby="policy-title" sx={{ maxBlockSize: "52dvh", overflowY: "auto", border: 1, borderColor: "divider", borderRadius: "var(--k-shape-borderRadius)", p: 2, mb: 2.5 }}>
        <RichText html={policy.body} />
      </Box>
      <Stack direction={{ xs: "column", sm: "row" }} spacing={1.5} sx={{ justifyContent: "space-between" }}>
        <Button variant="text" icon="logout" disabled={busy} onClick={() => void leave()}>
          {t("privacy.gate.leave")}
        </Button>
        <Button variant="filled" icon="check" busy={busy} onClick={() => void accept()}>
          {t("privacy.gate.accept")}
        </Button>
      </Stack>
    </Paper>
  );
}
