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
 * The picture of an account at the head of its page, or its initials when it has none; whoever may change the
 * profiles of others takes a picture away after a confirmation, such as one that does not belong in the campus.
 */

import Avatar from "@mui/material/Avatar";
import Box from "@mui/material/Box";
import IconButton from "@mui/material/IconButton";
import Tooltip from "@mui/material/Tooltip";
import { useEffect, useState } from "react";

import { ConfirmDialog, Icon, useToast } from "@kampus/ui";

import { browserApi } from "../../../api/browser";
import { useI18n } from "../../../i18n/I18nProvider";

/** `<AccountPicture account={id} initials="AL" name="Ada Lovelace" />` */
export function AccountPicture({ account, initials, name }: { readonly account: string; readonly initials: string; readonly name: string }) {
  const { t } = useI18n();
  const toast = useToast();
  const [url, setUrl] = useState<string | null>(null);
  const [asking, setAsking] = useState(false);
  const [busy, setBusy] = useState(false);

  useEffect(() => {
    let current = true;
    browserApi<{ readonly file: string }>(`/users/accounts/${account}/picture`)
      .then((picture) => browserApi<{ readonly url: string }>(`/files/files/${picture.file}/url`, { method: "POST" }))
      .then((signed) => current && setUrl(signed.url))
      .catch(() => current && setUrl(null));
    return () => {
      current = false;
    };
  }, [account]);

  async function remove() {
    setBusy(true);
    try {
      await browserApi(`/users/accounts/${account}/picture`, { method: "DELETE" });
      setUrl(null);
      toast(t("admin.people.picture.removed"), "success");
    } catch {
      toast(t("error.generic"), "danger");
    } finally {
      setBusy(false);
      setAsking(false);
    }
  }

  return (
    <Box sx={{ position: "relative", flexShrink: 0 }}>
      <Avatar
        src={url ?? undefined}
        alt={url ? t("admin.people.picture.of", { name }) : undefined}
        sx={{ inlineSize: 64, blockSize: 64, fontSize: "1.5rem", fontWeight: 700, backgroundImage: url ? undefined : "var(--k-palette-gradient-primary)", color: "primary.contrastText" }}
      >
        {initials}
      </Avatar>
      {url ? (
        <Tooltip title={t("admin.people.picture.remove")}>
          <IconButton
            size="small"
            aria-label={t("admin.people.picture.remove")}
            onClick={() => setAsking(true)}
            sx={{ position: "absolute", insetBlockEnd: -6, insetInlineEnd: -6, bgcolor: "background.paper", boxShadow: 1, "&:hover": { bgcolor: "background.paper" } }}
          >
            <Icon name="hide_image" size="small" />
          </IconButton>
        </Tooltip>
      ) : null}
      <ConfirmDialog
        open={asking}
        title={t("admin.people.picture.remove.title", { name })}
        confirmLabel={t("admin.people.picture.remove")}
        cancelLabel={t("changes.discard")}
        tone="danger"
        busy={busy}
        onConfirm={() => void remove()}
        onClose={() => setAsking(false)}
      >
        {t("admin.people.picture.remove.lead")}
      </ConfirmDialog>
    </Box>
  );
}
