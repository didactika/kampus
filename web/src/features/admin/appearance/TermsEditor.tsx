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
 * The words of the campus: how it calls a course, a category, a section, an activity or a material, in each installed
 * language, one and many; a word the campus sets is taken back to the one above.
 */

import Box from "@mui/material/Box";
import Stack from "@mui/material/Stack";
import Typography from "@mui/material/Typography";
import { useRouter } from "next/navigation";
import { useMemo, useState } from "react";

import { Button, ChangesBar, SectionCard, StatusBadge, TextField, useToast } from "@kampus/ui";

import { browserApi } from "../../../api/browser";
import { useI18n } from "../../../i18n/I18nProvider";
import { LANGUAGES } from "../../../i18n/translator";
import { LanguagePicker } from "../../editor/LanguagePicker";
import { PageHeader } from "../../shell/PageHeader";
import { useLeaveGuard } from "../../shell/LeaveGuard";

/** A term as the server answers it. */
export interface TermView {
  readonly code: string;
  readonly language: string;
  readonly singular: string;
  readonly plural: string;
  readonly origin: { readonly from: string; readonly scope?: string };
}

/** The props of `TermsEditor`. */
export interface TermsEditorProps {
  readonly scope: string;
  readonly language: string;
  readonly terms: readonly TermView[];
}

/** `<TermsEditor scope={campus} language="es" terms={terms} />` */
export function TermsEditor({ scope, language, terms }: TermsEditorProps) {
  const { t } = useI18n();
  const router = useRouter();
  const toast = useToast();
  const start = useMemo(() => Object.fromEntries(terms.map((term) => [term.code, { singular: term.singular, plural: term.plural }])), [terms]);
  const [values, setValues] = useState(start);
  const [busy, setBusy] = useState(false);
  const changed = terms.filter((term) => values[term.code]!.singular !== term.singular || values[term.code]!.plural !== term.plural);
  const guard = useLeaveGuard(changed.length > 0);
  const set = (code: string, form: "singular" | "plural", value: string) => setValues((current) => ({ ...current, [code]: { ...current[code]!, [form]: value } }));
  const name = (code: string) => (t(`${code}.term`) === `${code}.term` ? code : t(`${code}.term`));

  async function save() {
    setBusy(true);
    let failed = 0;
    for (const term of changed) {
      await browserApi(`/customise/scopes/${scope}/terms/${encodeURIComponent(term.code)}`, {
        method: "PUT",
        body: { language, singular: values[term.code]!.singular.trim(), plural: values[term.code]!.plural.trim(), locked: false },
      }).catch(() => {
        failed += 1;
      });
    }
    setBusy(false);
    toast(failed ? t("admin.failed", { n: failed }) : t("admin.terms.saved"), failed ? "danger" : "success");
    router.refresh();
  }

  async function reset(code: string) {
    setBusy(true);
    try {
      await browserApi(`/customise/scopes/${scope}/terms/${encodeURIComponent(code)}?language=${language}`, { method: "DELETE" });
      toast(t("admin.reset.done"), "success");
      router.refresh();
    } catch {
      toast(t("error.generic"), "danger");
    } finally {
      setBusy(false);
    }
  }

  return (
    <Stack spacing={2.5}>
      <PageHeader
        title={t("admin.page.terms")}
        lead={t("admin.page.terms.lead")}
        actions={<LanguagePicker languages={LANGUAGES} value={language} onChange={(code) => router.push(`?language=${code}`)} label={(n) => t("admin.terms.language", { language: n })} />}
      />
      <SectionCard title={t("admin.terms.words")}>
        {terms.map((term) => {
          const here = term.origin.from === "scope" && term.origin.scope === scope;
          return (
            <Box key={term.code} role="group" aria-label={name(term.code)} sx={{ display: "grid", gridTemplateColumns: { xs: "1fr", md: "12rem auto minmax(0, 1fr)" }, gap: 2, alignItems: "end", py: 2, "& + &": { borderTop: 1, borderColor: "divider" } }}>
              <Box>
                <Typography variant="subtitle1" sx={{ fontWeight: 600 }}>
                  {name(term.code)}
                </Typography>
                {here ? (
                  <Box sx={{ mt: 0.5 }}>
                    <StatusBadge label={t("admin.origin.here")} tone="primary" />
                  </Box>
                ) : null}
              </Box>
              <Stack direction="row" spacing={1.5}>
                <TextField label={t("admin.terms.singular")} width="short" value={values[term.code]!.singular} onChange={(event) => set(term.code, "singular", event.target.value)} />
                <TextField label={t("admin.terms.plural")} width="short" value={values[term.code]!.plural} onChange={(event) => set(term.code, "plural", event.target.value)} />
              </Stack>
              <Box>
                {here ? (
                  <Button variant="text" icon="restart_alt" busy={busy} onClick={() => void reset(term.code)}>
                    {t("admin.reset")}
                  </Button>
                ) : null}
              </Box>
            </Box>
          );
        })}
      </SectionCard>
      <ChangesBar open={changed.length > 0} label={t("admin.page.terms")} message={t("admin.changes", { n: changed.length })} saveLabel={t("admin.terms.save")} discardLabel={t("changes.discard")} busy={busy} onSave={() => void save()} onDiscard={() => setValues(start)} />
      {guard}
    </Stack>
  );
}
