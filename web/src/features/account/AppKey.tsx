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

/** The secret of a new authenticator app: the code an app scans and the key to type where it cannot. */

import Box from "@mui/material/Box";
import Typography from "@mui/material/Typography";
import { useEffect, useState } from "react";

import { Loading } from "@kampus/ui";

import type { TotpSetup } from "../../api/types";
import { useI18n } from "../../i18n/I18nProvider";

/** The key in groups of four, easier to read and type. */
function grouped(secret: string): string {
  return secret.replace(/(.{4})/g, "$1 ").trim();
}

/** `<AppKey setup={setup} />`; it waits while the secret is asked for. */
export function AppKey({ setup }: { readonly setup: TotpSetup | null | undefined }) {
  const { t } = useI18n();
  const [image, setImage] = useState<{ readonly of: string; readonly data: string } | null>(null);
  const uri = setup?.uri;

  useEffect(() => {
    if (!uri) return undefined;
    let live = true;
    // Only whoever adds an app needs what draws its code; without the drawing, the key is still there to type.
    void import("qrcode")
      .then(({ toDataURL }) => toDataURL(uri, { errorCorrectionLevel: "M", margin: 2, width: 200, color: { dark: "#000000", light: "#ffffff" } }))
      .then(
        (data) => live && setImage({ of: uri, data }),
        () => undefined,
      );
    return () => {
      live = false;
    };
  }, [uri]);

  if (!setup) return <Loading label={t("loading")} />;
  return (
    <>
      <Box sx={{ alignSelf: "center", p: 1, borderRadius: "var(--k-shape-large)", bgcolor: "#ffffff", lineHeight: 0, boxShadow: 1, blockSize: 216, inlineSize: 216 }}>{image?.of === uri ? <img src={image?.data} width={200} height={200} alt={t("totp.qr")} /> : null}</Box>
      <Box>
        <Typography variant="caption" color="text.secondary" component="p">
          {t("totp.secret")}
        </Typography>
        <Typography sx={{ fontFamily: "ui-monospace, SFMono-Regular, Menlo, monospace", wordBreak: "break-all", userSelect: "all" }}>{grouped(setup.secret)}</Typography>
      </Box>
    </>
  );
}
