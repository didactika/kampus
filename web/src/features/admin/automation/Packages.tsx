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
 * Packages of customisation: what the campus sets, of the kinds chosen, written to a file to take to another campus; and
 * a package read from a file, with every difference it would make shown before it is applied.
 */

import Box from "@mui/material/Box";
import Checkbox from "@mui/material/Checkbox";
import FormControlLabel from "@mui/material/FormControlLabel";
import FormGroup from "@mui/material/FormGroup";
import Stack from "@mui/material/Stack";
import Typography from "@mui/material/Typography";
import { useState } from "react";

import { Button, RowList, Row, SectionCard, StatusBadge, useToast } from "@kampus/ui";

import { browserApi } from "../../../api/browser";
import { useI18n } from "../../../i18n/I18nProvider";
import { PageHeader } from "../../shell/PageHeader";

/** The kinds a package holds. */
const KINDS = ["terms", "flags", "fields", "layouts", "menus", "theme", "rules"] as const;

/** An import read and waiting to be applied. */
interface ImportView {
  readonly id: string;
  readonly differences: readonly { readonly kind: string; readonly key: string; readonly before: unknown }[];
  readonly applied_at: string | null;
}

/** `<Packages scope={campus} />` */
export function Packages({ scope }: { readonly scope: string }) {
  const { t } = useI18n();
  const toast = useToast();
  const [kinds, setKinds] = useState<ReadonlySet<string>>(new Set(KINDS));
  const [busy, setBusy] = useState(false);
  const [pending, setPending] = useState<ImportView | null>(null);

  async function exportPackage() {
    setBusy(true);
    try {
      const exported = await browserApi<{ readonly package: unknown; readonly checksum: string }>(`/customise/scopes/${scope}/packages`, { method: "POST", body: { kinds: [...kinds] } });
      const blob = new Blob([JSON.stringify(exported.package, null, 2)], { type: "application/json" });
      const link = document.createElement("a");
      link.href = URL.createObjectURL(blob);
      link.download = `kampus-customisation-${exported.checksum.slice(0, 8)}.json`;
      link.click();
      URL.revokeObjectURL(link.href);
      toast(t("admin.packages.exported"), "success");
    } catch {
      toast(t("error.generic"), "danger");
    } finally {
      setBusy(false);
    }
  }

  async function read(file: File) {
    setBusy(true);
    try {
      const body = JSON.parse(await file.text()) as unknown;
      setPending(await browserApi<ImportView>(`/customise/scopes/${scope}/imports`, { method: "POST", body }));
    } catch {
      toast(t("admin.packages.invalid"), "danger");
    } finally {
      setBusy(false);
    }
  }

  async function apply() {
    if (!pending) return;
    setBusy(true);
    try {
      await browserApi(`/customise/imports/${pending.id}/apply`, { method: "POST" });
      toast(t("admin.packages.applied"), "success");
      setPending(null);
    } catch {
      toast(t("error.generic"), "danger");
    } finally {
      setBusy(false);
    }
  }

  return (
    <Stack spacing={2.5}>
      <PageHeader title={t("admin.page.packages")} lead={t("admin.page.packages.lead")} />
      <SectionCard title={t("admin.packages.export")} lead={t("admin.packages.export.lead")}>
        <Stack spacing={2}>
          <FormGroup row>
            {KINDS.map((kind) => (
              <FormControlLabel
                key={kind}
                control={
                  <Checkbox
                    checked={kinds.has(kind)}
                    onChange={(event) =>
                      setKinds((current) => {
                        const next = new Set(current);
                        if (event.target.checked) next.add(kind);
                        else next.delete(kind);
                        return next;
                      })
                    }
                  />
                }
                label={t(`admin.packages.kind.${kind}`)}
              />
            ))}
          </FormGroup>
          <Box>
            <Button variant="filled" icon="download" busy={busy} disabled={!kinds.size} onClick={() => void exportPackage()}>
              {t("admin.packages.export.do")}
            </Button>
          </Box>
        </Stack>
      </SectionCard>
      <SectionCard title={t("admin.packages.import")} lead={t("admin.packages.import.lead")}>
        <Stack spacing={2}>
          <Box>
            <Button variant="outlined" icon="upload" component="label" busy={busy}>
              {t("admin.packages.import.choose")}
              <input hidden type="file" accept="application/json,.json" onChange={(event) => event.target.files?.[0] && void read(event.target.files[0])} />
            </Button>
          </Box>
          {pending ? (
            <Stack spacing={1.5}>
              <Typography variant="subtitle2">{t("admin.packages.differences", { n: pending.differences.length })}</Typography>
              {pending.differences.length ? (
                <RowList label={t("admin.packages.import")}>
                  {pending.differences.map((d, index) => (
                    <Row key={`${d.kind}-${d.key}-${index}`} icon={d.before === null || d.before === undefined ? "add" : "edit"} title={d.key} meta={t(`admin.packages.kind.${d.kind}`)} actions={<StatusBadge label={d.before === null || d.before === undefined ? t("admin.packages.adds") : t("admin.packages.changes")} tone={d.before === null || d.before === undefined ? "success" : "info"} />} />
                  ))}
                </RowList>
              ) : null}
              <Stack direction="row" spacing={1}>
                <Button variant="filled" icon="check" busy={busy} disabled={!pending.differences.length} onClick={() => void apply()}>
                  {t("admin.packages.apply")}
                </Button>
                <Button variant="text" onClick={() => setPending(null)}>
                  {t("changes.discard")}
                </Button>
              </Stack>
            </Stack>
          ) : null}
        </Stack>
      </SectionCard>
    </Stack>
  );
}
