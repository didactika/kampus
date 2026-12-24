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
 * The theme of the campus: its colours, typeface, size, corners, density, motion and scheme, each as a field of its
 * kind with a preview of what it gives, saved from the floating bar; the theme taken back to the one above.
 */

import Box from "@mui/material/Box";
import Stack from "@mui/material/Stack";
import ToggleButton from "@mui/material/ToggleButton";
import ToggleButtonGroup from "@mui/material/ToggleButtonGroup";
import Typography from "@mui/material/Typography";
import { useMemo } from "react";

import { Button, ChangesBar, SectionCard, TextField } from "@kampus/ui";

import { browserApi } from "../../../api/browser";
import { useI18n } from "../../../i18n/I18nProvider";
import { PageHeader } from "../../shell/PageHeader";
import { BrandAssets } from "./BrandAssets";
import { useLeaveGuard } from "../../shell/LeaveGuard";
import { useAction } from "../../shell/useAction";
import { useDraft } from "../../shell/useDraft";

/** The colours with a role of their own. */
const COLOURS = ["primary", "secondary", "accent", "danger", "success", "warning", "info"] as const;

/** The tokens that are a choice among words, with their words. */
const CHOICES: Readonly<Record<string, readonly string[]>> = {
  density: ["comfortable", "compact"],
  motion: ["full", "reduced"],
  scheme: ["system", "light", "dark"],
};

/** The tokens that are pixels, with their bounds. */
const PIXELS: Readonly<Record<string, readonly [number, number]>> = { font_size: [12, 24], radius: [0, 28] };

/** The text colour that reads on a background: dark on light colours, white on dark ones (WCAG relative luminance). */
function readable(hex: string): string {
  const value = /^#[0-9a-f]{6}$/i.test(hex) ? hex : "#000000";
  const channel = (i: number) => {
    const c = parseInt(value.slice(i, i + 2), 16) / 255;
    return c <= 0.03928 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4;
  };
  const luminance = 0.2126 * channel(1) + 0.7152 * channel(3) + 0.0722 * channel(5);
  return (luminance + 0.05) / 0.05 > 1.05 / (luminance + 0.05) ? "#111827" : "#ffffff";
}

/** The values of a theme by token: colours, families and words are texts, pixels are numbers. */
type Tokens = Readonly<Record<string, string | number>>;

/** The props of `ThemeEditor`. */
export interface ThemeEditorProps {
  readonly scope: string;
  /** Every token with the value that applies. */
  readonly tokens: Tokens;
  /** Whether the campus sets anything of its own. */
  readonly own: boolean;
}

/** `<ThemeEditor scope={campus} tokens={tokens} own />` */
export function ThemeEditor({ scope, tokens, own }: ThemeEditorProps) {
  const { t } = useI18n();
  const { busy, run } = useAction({ refresh: true });
  const { draft: values, change, dirty, discard, settle } = useDraft(tokens);
  const changed = useMemo(() => Object.keys(values).filter((k) => values[k] !== tokens[k]), [values, tokens]);
  const guard = useLeaveGuard(dirty);
  const text = (name: string) => String(values[name] ?? "");
  const set = (name: string, value: string | number) => change((current) => ({ ...current, [name]: value }));

  const save = () =>
    run(
      async () => {
        await browserApi(`/customise/scopes/${scope}/theme`, { method: "PUT", body: { tokens: Object.fromEntries(changed.map((k) => [k, values[k]])), locked: false } });
        settle(values);
      },
      { done: t("admin.theme.saved"), otherwise: t("admin.theme.failed") },
    );

  const reset = () =>
    run(
      async () => {
        await browserApi(`/customise/scopes/${scope}/theme`, { method: "DELETE" });
        discard();
      },
      { done: t("admin.theme.reset.done") },
    );

  const choice = (name: string) => (
    <ToggleButtonGroup
      exclusive
      size="small"
      value={values[name]}
      aria-label={t(`admin.theme.token.${name}`)}
      onChange={(_, next: string | null) => next && set(name, next)}
      sx={{ "& .MuiToggleButton-root": { textTransform: "none", px: 1.75, fontWeight: 600 } }}
    >
      {CHOICES[name]!.map((word) => (
        <ToggleButton key={word} value={word}>
          {t(`admin.theme.${name}.${word}`)}
        </ToggleButton>
      ))}
    </ToggleButtonGroup>
  );
  const row = (name: string, field: React.ReactNode) => (
    <Box key={name} sx={{ display: "flex", alignItems: "center", justifyContent: "space-between", gap: 2, flexWrap: "wrap", py: 1.25, "& + &": { borderTop: 1, borderColor: "divider" } }}>
      <Typography variant="body1" sx={{ fontWeight: 600 }} id={`token-${name}`}>
        {t(`admin.theme.token.${name}`)}
      </Typography>
      {field}
    </Box>
  );

  return (
    <Stack spacing={2.5}>
      <PageHeader
        title={t("admin.page.theme")}
        lead={t("admin.page.theme.lead")}
        actions={
          own ? (
            <Button variant="outlined" icon="restart_alt" busy={busy} onClick={() => void reset()}>
              {t("admin.theme.reset")}
            </Button>
          ) : undefined
        }
      />
      <Box sx={{ display: "grid", gap: 2.5, gridTemplateColumns: { xs: "minmax(0, 1fr)", lg: "minmax(0, 1fr) 320px" }, alignItems: "start" }}>
        <Stack spacing={2.5}>
          <BrandAssets scope={scope} />
          <SectionCard title={t("admin.theme.colours")} lead={t("admin.theme.colours.lead")}>
            <Box sx={{ display: "grid", gap: 1.5, gridTemplateColumns: { xs: "minmax(0, 1fr) minmax(0, 1fr)", sm: "repeat(3, minmax(0, 1fr))" } }}>
              {COLOURS.map((name) => (
                <Stack key={name} direction="row" spacing={1.25} sx={{ alignItems: "center", p: 1, border: 1, borderColor: "divider", borderRadius: "var(--k-shape-borderRadius)" }}>
                  <Box
                    component="input"
                    type="color"
                    value={text(name) || "#000000"}
                    aria-label={t(`admin.theme.token.${name}`)}
                    onChange={(event: React.ChangeEvent<HTMLInputElement>) => set(name, event.target.value)}
                    sx={{ inlineSize: 36, blockSize: 36, p: 0, border: 0, borderRadius: "var(--k-shape-borderRadius)", cursor: "pointer", bgcolor: "transparent" }}
                  />
                  <Box sx={{ minInlineSize: 0 }}>
                    <Typography variant="body2" sx={{ fontWeight: 600 }}>
                      {t(`admin.theme.token.${name}`)}
                    </Typography>
                    <Typography variant="caption" color="text.secondary" sx={{ fontFamily: "monospace" }}>
                      {values[name]}
                    </Typography>
                  </Box>
                </Stack>
              ))}
            </Box>
          </SectionCard>
          <SectionCard title={t("admin.theme.type")}>
            <Stack spacing={2}>
              <TextField label={t("admin.theme.token.font_family")} hint={t("admin.theme.font.hint")} width="long" value={text("font_family")} onChange={(event) => set("font_family", event.target.value)} />
              <TextField label={t("admin.theme.token.font_family_brand")} width="long" value={text("font_family_brand")} onChange={(event) => set("font_family_brand", event.target.value)} />
            </Stack>
          </SectionCard>
          <SectionCard title={t("admin.theme.shape")}>
            {Object.entries(PIXELS).map(([name, [min, max]]) =>
              row(
                name,
                <TextField
                  label={t(`admin.theme.token.${name}`)}
                  type="number"
                  width="number"
                  value={values[name] ?? ""}
                  inputProps={{ min, max }}
                  hint={t("admin.range", { min, max })}
                  onChange={(event) => set(name, event.target.value === "" ? "" : Number(event.target.value))}
                />,
              ),
            )}
            {["density", "motion", "scheme"].map((name) => row(name, choice(name)))}
          </SectionCard>
        </Stack>
        <Box sx={{ position: { lg: "sticky" }, top: { lg: 96 } }}>
          <SectionCard title={t("admin.theme.preview")}>
            <Stack spacing={1.5} sx={{ fontFamily: text("font_family") || undefined, fontSize: `${values["font_size"] ?? 16}px` }}>
              <Box sx={{ p: 2, color: readable(text("primary")), borderRadius: `${values["radius"] ?? 12}px`, bgcolor: text("primary") }}>
                <Typography sx={{ fontFamily: text("font_family_brand") || undefined, fontWeight: 700, fontSize: "1.25em" }}>{t("app.name")}</Typography>
                <Typography sx={{ fontSize: "0.85em" }}>{t("admin.theme.preview.lead")}</Typography>
              </Box>
              <Stack direction="row" spacing={1} sx={{ flexWrap: "wrap", gap: 1 }}>
                {COLOURS.slice(0, 4).map((name) => (
                  <Box key={name} sx={{ px: 1.5, py: 0.75, borderRadius: `${values["radius"] ?? 12}px`, bgcolor: text(name), color: readable(text(name)), fontSize: "0.85em", fontWeight: 600 }}>
                    {t(`admin.theme.token.${name}`)}
                  </Box>
                ))}
              </Stack>
              <Typography variant="caption" color="text.secondary">
                {t("admin.theme.preview.note")}
              </Typography>
            </Stack>
          </SectionCard>
        </Box>
      </Box>
      <ChangesBar open={dirty} label={t("admin.page.theme")} message={t("admin.changes", { n: changed.length })} saveLabel={t("admin.theme.save")} discardLabel={t("changes.discard")} busy={busy} onSave={() => void save()} onDiscard={discard} />
      {guard}
    </Stack>
  );
}
