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

/** The secret of an authenticator app as the person takes it: a QR code to scan, and the same key to type. */

import Box from "@mui/material/Box";
import Typography from "@mui/material/Typography";
import { useEffect, useState } from "react";

import { Loading } from "@kampus/ui";

import { useI18n } from "../../i18n/I18nProvider";
import { grouped, type TotpSetup } from "./totp";

/** The side of the QR code. */
const SIDE = 200;

/** `<TotpKey setup={setup} />`; when the QR code cannot be drawn the key is enough. */
export function TotpKey({ setup }: { readonly setup: TotpSetup }) {
  const { t } = useI18n();
  const [image, setImage] = useState<string | null | undefined>(undefined);

  useEffect(() => {
    let live = true;
    // Only whoever adds an app needs what draws its code.
    import("qrcode")
      .then(({ toDataURL }) => toDataURL(setup.uri, { errorCorrectionLevel: "M", margin: 2, width: SIDE, color: { dark: "#000000", light: "#ffffff" } }))
      .then((data) => live && setImage(data))
      .catch(() => live && setImage(null));
    return () => {
      live = false;
    };
  }, [setup.uri]);

  return (
    <>
      {image === undefined ? <Loading label={t("loading")} /> : null}
      {image ? (
        <Box sx={{ alignSelf: "center", p: 1, borderRadius: "var(--k-shape-large)", bgcolor: "#ffffff", lineHeight: 0, boxShadow: 1 }}>
          <img src={image} width={SIDE} height={SIDE} alt={t("totp.qr")} />
        </Box>
      ) : null}
      <Box>
        <Typography variant="caption" color="text.secondary" component="p">
          {t("totp.secret")}
        </Typography>
        <Typography sx={{ fontFamily: "ui-monospace, SFMono-Regular, Menlo, monospace", wordBreak: "break-all", userSelect: "all" }}>{grouped(setup.secret)}</Typography>
      </Box>
    </>
  );
}
