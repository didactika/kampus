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
 * The name, the logo and the mark of a scope: the name in a field; each picture shown as it applies (set here or above), replaced from an image sent at once,
 * or taken away so the one above, or Kampus's, applies again.
 */

import Box from "@mui/material/Box";
import Stack from "@mui/material/Stack";
import Typography from "@mui/material/Typography";
import { useEffect, useRef, useState } from "react";

import { Button, SectionCard, StatusBadge, useToast } from "@kampus/ui";

import { browserApi } from "../../../api/browser";
import { ApiError } from "../../../api/problem";
import type { Brand } from "../../../api/types";
import { useI18n } from "../../../i18n/I18nProvider";
import { uploadFile } from "../../files/upload";
import { BrandName } from "./BrandName";

/** An asset of the brand as the API answers it. */
type BrandView = Brand["assets"][number];

/** The kinds, in order, with the size they are shown at. */
const KINDS = [
  { kind: "logo", width: 200, height: 56 },
  { kind: "mark", width: 56, height: 56 },
] as const;

/** `<BrandAssets scope={campus} />` */
export function BrandAssets({ scope }: { readonly scope: string }) {
  const { t } = useI18n();
  const toast = useToast();
  const [assets, setAssets] = useState<readonly BrandView[]>([]);
  const [busy, setBusy] = useState<string | null>(null);
  const [version, setVersion] = useState(0);
  const inputs = useRef<Record<string, HTMLInputElement | null>>({});

  useEffect(() => {
    let current = true;
    browserApi<Brand>(`/customise/scopes/${scope}/brand`)
      .then((brand) => current && setAssets(brand.assets))
      .catch(() => current && setAssets([]));
    return () => {
      current = false;
    };
  }, [scope, version]);

  async function put(kind: string, file: string | null, done: string) {
    await browserApi(`/customise/scopes/${scope}/brand/${kind}`, { method: "PUT", body: { file } });
    toast(done, "success");
    setVersion((v) => v + 1);
  }

  async function send(kind: string, chosen: File) {
    setBusy(kind);
    try {
      const file = await uploadFile(chosen, { area: "customise.brand", scope }, () => undefined).done;
      await put(kind, file.id, t("admin.brand.saved"));
    } catch (error) {
      toast(error instanceof ApiError && error.code === "files.too_large" ? t("admin.brand.too_large") : error instanceof ApiError && error.code === "files.type_not_allowed" ? t("admin.brand.type") : t("error.generic"), "danger");
    } finally {
      setBusy(null);
    }
  }

  async function remove(kind: string) {
    setBusy(kind);
    try {
      await put(kind, null, t("admin.brand.removed"));
    } catch {
      toast(t("error.generic"), "danger");
    } finally {
      setBusy(null);
    }
  }

  return (
    <SectionCard title={t("admin.brand.title")} lead={t("admin.brand.lead")}>
      <Stack spacing={2.5}>
        <BrandName scope={scope} />
        {KINDS.map(({ kind, width, height }) => {
          const asset = assets.find((a) => a.kind === kind);
          const own = asset?.scope === scope;
          return (
            <Stack key={kind} direction={{ xs: "column", sm: "row" }} spacing={2} sx={{ alignItems: { sm: "center" } }}>
              <Box sx={{ inlineSize: width, blockSize: height, display: "grid", placeItems: "center", border: 1, borderColor: "divider", borderRadius: 2, bgcolor: "background.default", overflow: "hidden", flexShrink: 0 }}>
                {asset ? <Box component="img" src={asset.url} alt={t(`admin.brand.${kind}`)} sx={{ maxInlineSize: "100%", maxBlockSize: "100%", objectFit: "contain" }} /> : <Box component="img" src="/kampus-icon.svg" alt="" sx={{ inlineSize: 32, blockSize: 32, opacity: 0.6 }} />}
              </Box>
              <Stack spacing={0.75} sx={{ flex: 1, minInlineSize: 0 }}>
                <Stack direction="row" spacing={1} sx={{ alignItems: "center" }}>
                  <Typography variant="subtitle2">{t(`admin.brand.${kind}`)}</Typography>
                  {asset && !own ? <StatusBadge label={t("admin.origin.above")} tone="info" /> : null}
                  {!asset ? <StatusBadge label={t("admin.brand.default")} tone="neutral" /> : null}
                </Stack>
                <Typography variant="caption" color="text.secondary">
                  {t(`admin.brand.${kind}.hint`)}
                </Typography>
                <Stack direction="row" spacing={1}>
                  <Button variant="outlined" size="small" icon="upload" busy={busy === kind} onClick={() => inputs.current[kind]?.click()}>
                    {asset && own ? t("admin.brand.change") : t("admin.brand.add")}
                  </Button>
                  {asset && own ? (
                    <Button variant="text" size="small" tone="danger" icon="delete" busy={busy === kind} onClick={() => void remove(kind)}>
                      {t("admin.brand.remove")}
                    </Button>
                  ) : null}
                </Stack>
                <input
                  ref={(element) => {
                    inputs.current[kind] = element;
                  }}
                  hidden
                  type="file"
                  accept="image/png,image/jpeg,image/webp"
                  aria-label={t(`admin.brand.${kind}`)}
                  onChange={(event) => {
                    const chosen = event.target.files?.[0];
                    event.target.value = "";
                    if (chosen) void send(kind, chosen);
                  }}
                />
              </Stack>
            </Stack>
          );
        })}
      </Stack>
    </SectionCard>
  );
}
