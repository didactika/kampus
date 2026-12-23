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
// @package   @kampus/widget-welcome
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------


"use client";

import { useId } from "react";

/**
 * The welcome of the home of a campus: a band in the colours of the brand that greets the person, says what the page
 * is for and shows at a glance how many courses, categories and unread notifications there are.
 */

import Box from "@mui/material/Box";
import Stack from "@mui/material/Stack";
import Typography from "@mui/material/Typography";
import Link from "next/link";

import { Icon } from "@kampus/ui";

import { EditableText, useI18n } from "@kampus/web/host/client";

/** One figure of the welcome. */
interface Figure {
  readonly icon: string;
  readonly label: string;
  readonly value: number;
  readonly href?: string;
}

/** The figures of the welcome. */
export interface WelcomeFigures {
  /** How many courses the catalogue has. */
  readonly courses: number;
  /** How many categories hold them, when the catalogue tells it. */
  readonly categories: number | null;
  /** How many notifications are unread, when the person may see them. */
  readonly unread: number | null;
}

/** The props of `Welcome`. */
export interface WelcomeProps {
  /** The name to greet. */
  readonly name: string;
  /** A heading of the scope instead of the greeting: a text, or one per language. */
  readonly heading?: unknown;
  /** The figures, when the welcome shows them. */
  readonly figures: WelcomeFigures | null;
}

/** `<Welcome name="lea" courses={12} categories={3} unread={2} />` */
export function Welcome({ name, heading, figures: counts }: WelcomeProps) {
  const { t, number } = useI18n();
  // A page may hold more than one welcome, so each names its own heading.
  const title = useId();
  const figures: Figure[] = counts
    ? [
        { icon: "school", label: t("stats.courses"), value: counts.courses, href: "/courses" },
        ...(counts.categories === null ? [] : [{ icon: "category", label: t("stats.categories"), value: counts.categories }]),
        ...(counts.unread === null ? [] : [{ icon: "notifications", label: t("stats.unread"), value: counts.unread, href: "/notifications" }]),
      ]
    : [];
  return (
    <Box
      component="section"
      aria-labelledby={title}
      sx={{
        position: "relative",
        overflow: "hidden",
        p: { xs: 3, md: 5 },
        borderRadius: (theme) => `${theme.shape.extraLarge}px`,
        color: "brand.contrastText",
        background:
          "radial-gradient(circle at 88% 0%, color-mix(in srgb, var(--k-palette-accent-main) 30%, transparent) 0 14%, transparent 44%), radial-gradient(circle at -5% 115%, color-mix(in srgb, var(--k-palette-brand-contrastText) 10%, transparent) 0 28%, transparent 52%), var(--k-palette-gradient-bar)",
        boxShadow: 3,
      }}
    >
      <Box
        aria-hidden
        sx={{
          position: "absolute",
          inset: 0,
          opacity: 0.2,
          backgroundImage: "radial-gradient(currentColor 1px, transparent 1.5px)",
          backgroundSize: "22px 22px",
          maskImage: "linear-gradient(250deg, black, transparent 55%)",
          pointerEvents: "none",
        }}
      />
      <Typography variant="overline" sx={{ position: "relative", opacity: 0.85, letterSpacing: "0.12em", textTransform: "uppercase" }}>
        {t("app.name")}
      </Typography>
      <EditableText id={title} setting="heading" value={heading} fallback={t("home.greeting", { name })} variant="h1" component="h1" sx={{ position: "relative", mt: 1, fontSize: { md: "2.75rem" }, lineHeight: 1.15, maxInlineSize: "30ch" }} />
      <Typography variant="body1" sx={{ position: "relative", mt: 1.5, opacity: 0.9, maxInlineSize: "52ch" }}>
        {t("home.lead")}
      </Typography>
      {figures.length ? (
        <Box sx={{ position: "relative", display: "grid", gridTemplateColumns: { xs: "repeat(3, minmax(0, 1fr))", sm: "repeat(3, minmax(0, 170px))" }, gap: 1.5, mt: 4 }}>
          {figures.map((figure) => {
            const tile = (
              <Stack
                direction={{ xs: "column", sm: "row" }}
                spacing={{ xs: 0.5, sm: 1.5 }}
                sx={{
                  alignItems: { xs: "flex-start", sm: "center" },
                  px: { xs: 1.5, sm: 2 },
                  py: 1.5,
                  blockSize: "100%",
                  borderRadius: "var(--k-shape-large)",
                  bgcolor: "color-mix(in srgb, currentColor 12%, transparent)",
                  border: "1px solid color-mix(in srgb, currentColor 18%, transparent)",
                  backdropFilter: "blur(6px)",
                  transition: "background-color 200ms",
                  ...(figure.href ? { "&:hover": { bgcolor: "color-mix(in srgb, currentColor 20%, transparent)" } } : {}),
                }}
              >
                <Icon name={figure.icon} />
                <Box>
                  <Typography variant="h3" component="span" sx={{ display: "block", lineHeight: 1.1 }}>
                    {number(figure.value)}
                  </Typography>
                  <Typography variant="caption" sx={{ opacity: 0.85 }}>
                    {figure.label}
                  </Typography>
                </Box>
              </Stack>
            );
            return figure.href ? (
              <Box key={figure.label} component={Link} href={figure.href} sx={{ color: "inherit", textDecoration: "none", borderRadius: "var(--k-shape-large)" }}>
                {tile}
              </Box>
            ) : (
              <Box key={figure.label}>{tile}</Box>
            );
          })}
        </Box>
      ) : null}
    </Box>
  );
}
