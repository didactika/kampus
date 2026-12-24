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

import { Button, RowList, Row, SectionCard, StatusBadge } from "@kampus/ui";

import { browserApi } from "../../../api/browser";
import { useI18n } from "../../../i18n/I18nProvider";
import { downloadText } from "../../files/download";
import { PageHeader } from "../../shell/PageHeader";
import { useAction } from "../../shell/useAction";
import { packageProblems, type PackageProblem } from "./package-problems";

/** The kinds a package holds. */
const KINDS = ["terms", "flags", "fields", "layouts", "menus", "theme", "rules"] as const;

/** How many of the things wrong with a package are listed; the rest are counted. */
const LISTED = 50;

/** An import read and waiting to be applied. */
interface ImportView {
  readonly id: string;
  readonly differences: readonly { readonly kind: string; readonly key: string; readonly before: unknown }[];
  readonly not_applicable: readonly { readonly kind: string; readonly key: string; readonly missing: string; readonly partial: boolean }[];
  readonly applied_at: string | null;
}

/** `<Packages scope={campus} />` */
export function Packages({ scope }: { readonly scope: string }) {
  const { t } = useI18n();
  const { busy, run } = useAction();
  const [kinds, setKinds] = useState<ReadonlySet<string>>(new Set(KINDS));
  const [pending, setPending] = useState<ImportView | null>(null);
  const [refused, setRefused] = useState<readonly PackageProblem[]>([]);

  const exportPackage = () =>
    run(
      async () => {
        const exported = await browserApi<{ readonly package: unknown; readonly checksum: string }>(`/customise/scopes/${scope}/packages`, { method: "POST", body: { kinds: [...kinds] } });
        downloadText(`kampus-customisation-${exported.checksum.slice(0, 8)}.json`, JSON.stringify(exported.package, null, 2), "application/json");
      },
      { done: t("admin.packages.exported") },
    );

  const read = (file: File) =>
    run(
      async () => {
        setPending(null);
        setRefused([]);
        const content = JSON.parse(await file.text()) as unknown;
        try {
          setPending(await browserApi<ImportView>(`/customise/scopes/${scope}/imports`, { method: "POST", body: content }));
        } catch (failure) {
          setRefused(packageProblems(t, failure, content));
          throw failure;
        }
      },
      { words: { "customise.package_invalid": t("admin.packages.refused") }, otherwise: t("admin.packages.invalid") },
    );

  const apply = () =>
    pending &&
    run(
      async () => {
        await browserApi(`/customise/imports/${pending.id}/apply`, { method: "POST" });
        setPending(null);
      },
      // What a package brings, such as a theme or a menu, shows in the page around at once.
      { done: t("admin.packages.applied"), refresh: true },
    );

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
              <input hidden type="file" accept="application/json,.json" onChange={(event) => {
                  const [file] = event.target.files ?? [];
                  // Emptied, so the same file corrected may be chosen again.
                  event.target.value = "";
                  if (file) void read(file);
                }} />
            </Button>
          </Box>
          {refused.length ? (
            <Stack spacing={1.5} role="status">
              <Typography variant="subtitle2">{t("admin.packages.problems", { n: refused.length })}</Typography>
              <RowList label={t("admin.packages.refused")}>
                {refused.slice(0, LISTED).map((problem) => {
                  const kind = problem.kind ? t(`admin.packages.kind.${problem.kind}`) : t("admin.packages.itself");
                  return <Row key={`${problem.kind}-${problem.item}-${problem.why}`} icon="error" title={problem.item ?? kind} meta={problem.item ? `${kind} · ${problem.why}` : problem.why} />;
                })}
              </RowList>
              {refused.length > LISTED ? <Typography variant="body2" color="text.secondary">{t("admin.packages.problems.rest", { n: refused.length - LISTED })}</Typography> : null}
            </Stack>
          ) : null}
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
              {pending.not_applicable.length ? (
                <Stack spacing={1} role="status">
                  <Typography variant="subtitle2">{t("admin.packages.left_out", { n: pending.not_applicable.length })}</Typography>
                  <Typography variant="body2" color="text.secondary">
                    {t("admin.packages.left_out.lead")}
                  </Typography>
                  <RowList label={t("admin.packages.left_out.list")}>
                    {pending.not_applicable.slice(0, LISTED).map((part) => (
                      <Row
                        key={`${part.kind}-${part.key}-${part.missing}`}
                        icon="info"
                        title={part.key}
                        meta={`${t(`admin.packages.kind.${part.kind}`)} · ${t("admin.packages.left_out.needs", { missing: part.missing })}`}
                        actions={<StatusBadge label={part.partial ? t("admin.packages.left_out.part") : t("admin.packages.left_out.whole")} tone="warning" />}
                      />
                    ))}
                  </RowList>
                  {pending.not_applicable.length > LISTED ? <Typography variant="body2" color="text.secondary">{t("admin.packages.left_out.rest", { n: pending.not_applicable.length - LISTED })}</Typography> : null}
                </Stack>
              ) : null}
              <Stack direction="row" spacing={1}>
                <Button variant="filled" icon="check" busy={busy} disabled={!pending.differences.length} onClick={() => void apply()}>
                  {t("admin.packages.apply")}
                </Button>
                <Button variant="text" onClick={() => setPending(null)}>
                  {t("action.cancel")}
                </Button>
              </Stack>
            </Stack>
          ) : null}
        </Stack>
      </SectionCard>
    </Stack>
  );
}
