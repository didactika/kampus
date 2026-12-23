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
import { useMemo } from "react";

import { Button, ChangesBar, SectionCard, StatusBadge, TextField, useToast } from "@kampus/ui";

import { browserApi } from "../../../api/browser";
import { each } from "../../../api/each";
import { useI18n } from "../../../i18n/I18nProvider";
import { LanguagePicker } from "../../editor/LanguagePicker";
import { PageHeader } from "../../shell/PageHeader";
import { useLeaveGuard } from "../../shell/LeaveGuard";
import { useAction } from "../../shell/useAction";
import { useDraft } from "../../shell/useDraft";

/** A term as the server answers it. */
export interface TermView {
  readonly code: string;
  readonly language: string;
  readonly singular: string;
  readonly plural: string;
  readonly origin: { readonly from: string; readonly scope?: string };
}

/** A word, one and many. */
interface Forms {
  readonly singular: string;
  readonly plural: string;
}

/** The props of `TermsEditor`. */
export interface TermsEditorProps {
  readonly scope: string;
  readonly language: string;
  readonly terms: readonly TermView[];
}

/** `<TermsEditor scope={campus} language="es" terms={terms} />` */
export function TermsEditor({ scope, language, terms }: TermsEditorProps) {
  const { t, or, languages } = useI18n();
  const router = useRouter();
  const toast = useToast();
  const { busy, run } = useAction({ refresh: true });
  const start = useMemo(() => Object.fromEntries(terms.map((term) => [term.code, { singular: term.singular, plural: term.plural }])), [terms]);
  const { draft: values, change, dirty, discard, settle } = useDraft<Readonly<Record<string, Forms>>>(start);
  const formsOf = (code: string): Forms => values[code] ?? { singular: "", plural: "" };
  const changed = terms.filter((term) => formsOf(term.code).singular !== term.singular || formsOf(term.code).plural !== term.plural);
  const guard = useLeaveGuard(dirty);
  const set = (code: string, form: "singular" | "plural", value: string) => change((current) => ({ ...current, [code]: { ...formsOf(code), ...current[code], [form]: value } }));
  const name = (code: string) => or(`${code}.term`, code);

  /** Saves each word changed on its own; those that could not be saved stay to save. */
  const save = () =>
    run(async () => {
      const failed = await each(changed, ({ code }) =>
        browserApi(`/customise/scopes/${scope}/terms/${encodeURIComponent(code)}`, { method: "PUT", body: { language, singular: formsOf(code).singular.trim(), plural: formsOf(code).plural.trim(), locked: false } }),
      );
      const kept = new Set(failed.map(({ item }) => item.code));
      settle(Object.fromEntries(Object.entries(values).map(([code, forms]) => [code, kept.has(code) ? (start[code] ?? forms) : forms])));
      toast(failed.length ? t("admin.failed", { n: failed.length }) : t("admin.terms.saved"), failed.length ? "danger" : "success");
    });

  const reset = (code: string) =>
    run(
      async () => {
        await browserApi(`/customise/scopes/${scope}/terms/${encodeURIComponent(code)}?language=${language}`, { method: "DELETE" });
        // What is written of the word is given up with it, so it follows the one above; the others stay to save.
        change((current) => ({ ...current, [code]: start[code] ?? formsOf(code) }));
      },
      { done: t("admin.reset.done") },
    );

  return (
    <Stack spacing={2.5}>
      <PageHeader
        title={t("admin.page.terms")}
        lead={t("admin.page.terms.lead")}
        actions={<LanguagePicker languages={languages} value={language} onChange={(code) => router.push(`?language=${code}`)} label={(n) => t("admin.terms.language", { language: n })} />}
      />
      <SectionCard title={t("admin.terms.words")}>
        {terms.map((term) => {
          const here = term.origin.from === "scope" && term.origin.scope === scope;
          return (
            <Box key={term.code} role="group" aria-label={name(term.code)} sx={{ display: "grid", gridTemplateColumns: { xs: "minmax(0, 1fr)", md: "12rem auto minmax(0, 1fr)" }, gap: 2, alignItems: "end", py: 2, "& + &": { borderTop: 1, borderColor: "divider" } }}>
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
                <TextField label={t("admin.terms.singular")} width="short" value={formsOf(term.code).singular} onChange={(event) => set(term.code, "singular", event.target.value)} />
                <TextField label={t("admin.terms.plural")} width="short" value={formsOf(term.code).plural} onChange={(event) => set(term.code, "plural", event.target.value)} />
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
      <ChangesBar open={dirty} label={t("admin.page.terms")} message={t("admin.changes", { n: changed.length })} saveLabel={t("admin.terms.save")} discardLabel={t("changes.discard")} busy={busy} onSave={() => void save()} onDiscard={discard} />
      {guard}
    </Stack>
  );
}
