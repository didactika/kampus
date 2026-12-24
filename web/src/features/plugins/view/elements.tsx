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
// @package   web/src
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

"use client";

/**
 * The elements of a view, each drawn with the components of the campus. A view says what something is and the campus how
 * it looks, so the same view reads well on a card, on a page and on a narrow screen. A kind this version does not know
 * is left out: the campus refuses it before it gets here.
 */

import Alert from "@mui/material/Alert";
import AlertTitle from "@mui/material/AlertTitle";
import Box from "@mui/material/Box";
import Card from "@mui/material/Card";
import CardContent from "@mui/material/CardContent";
import IconButton from "@mui/material/IconButton";
import LinearProgress from "@mui/material/LinearProgress";
import Link from "@mui/material/Link";
import Stack from "@mui/material/Stack";
import Table from "@mui/material/Table";
import TableBody from "@mui/material/TableBody";
import TableCell from "@mui/material/TableCell";
import TableHead from "@mui/material/TableHead";
import TableRow from "@mui/material/TableRow";
import Typography from "@mui/material/Typography";
import NextLink from "next/link";
import { Fragment, useId, useState, type ReactNode } from "react";

import { Button, ConfirmDialog, Icon, Row, RowList, ScrollRegion, SectionCard, StatusBadge, VisuallyHidden, type StatusTone } from "@kampus/ui";

import { useI18n } from "../../../i18n/I18nProvider";
import { EmptyState } from "../../shell/EmptyState";
import { useView, type ViewElement, type ViewPress } from "./context";
import { ViewForm } from "./ViewForm";

/** The level of the headings of the elements: that of a title in the page. */
type Level = 2 | 3 | 4;

/** An element of a kind. */
type Of<K extends ViewElement["kind"]> = Extract<ViewElement, { readonly kind: K }>;

/** One level deeper. */
const under = (level: Level): Level => (level === 2 ? 3 : 4);

/** The tone of a badge for each tone of a view. */
const BADGES: Readonly<Record<string, StatusTone>> = { neutral: "neutral", info: "info", success: "success", warning: "warning", danger: "danger" };

/** The severity of a notice for each tone of a view. */
const NOTICES = { neutral: "info", info: "info", success: "success", warning: "warning", danger: "error" } as const;

/** How each style of a text is written. */
const STYLES = {
  normal: { variant: "body1" },
  strong: { variant: "body1", sx: { fontWeight: 600 } },
  quiet: { variant: "body2", color: "text.secondary" },
  large: { variant: "h2", component: "p" },
} as const;

/** The elements under one another. */
export function Elements({ body, level }: { readonly body: readonly ViewElement[]; readonly level: Level }) {
  return body.map((element, at) => <Fragment key={at}>{drawn(element, level)}</Fragment>);
}

/** The elements of a page: those with a card of their own, and the others together on one. */
export function Groups({ body, level }: { readonly body: readonly ViewElement[]; readonly level: Level }) {
  const groups: ViewElement[][] = [];
  const apart = (element: ViewElement) => element.kind === "section" || element.kind === "columns" || element.kind === "notice";
  let last: ViewElement | undefined;
  for (const element of body) {
    if (!last || apart(last) || apart(element)) groups.push([element]);
    else groups.at(-1)!.push(element);
    last = element;
  }
  return groups.map((group, at) =>
    apart(group[0]!) ? (
      <Fragment key={at}>{drawn(group[0]!, level, true)}</Fragment>
    ) : (
      <Card key={at}>
        <CardContent sx={{ p: { xs: 2.5, md: 4 }, "&:last-child": { pb: { xs: 2.5, md: 4 } } }}>
          <Stack spacing={2}>
            <Elements body={group} level={level} />
          </Stack>
        </CardContent>
      </Card>
    ),
  );
}

/** An element; `carded` when a section takes a card of its own. */
function drawn(element: ViewElement, level: Level, carded = false): ReactNode {
  switch (element.kind) {
    case "heading": {
      const own = element.level === "detail" ? under(level) : level;
      return (
        <Typography variant={own === 2 ? "h3" : own === 3 ? "h4" : "subtitle1"} component={`h${own}`} sx={{ overflowWrap: "anywhere" }}>
          {element.text}
        </Typography>
      );
    }
    case "text": {
      const { sx, ...look } = { sx: {}, ...STYLES[element.style ?? "normal"] };
      return (
        <Typography {...look} sx={{ ...sx, whiteSpace: "pre-line", overflowWrap: "anywhere" }}>
          {element.text}
        </Typography>
      );
    }
    case "number":
    case "moment":
    case "day":
    case "link":
      return (
        <Typography variant="body1" component="p">
          <Inline element={element} />
        </Typography>
      );
    case "badge":
    case "button":
      return (
        <div>
          <Inline element={element} />
        </div>
      );
    case "progress":
    case "row":
      return <Inline element={element} />;
    case "image":
      return <Picture element={element} />;
    case "notice":
      return (
        <Alert severity={NOTICES[element.tone ?? "neutral"]} sx={{ whiteSpace: "pre-line", overflowWrap: "anywhere" }}>
          {element.title ? <AlertTitle>{element.title}</AlertTitle> : null}
          {element.text}
        </Alert>
      );
    case "list":
      return <Things element={element} />;
    case "facts":
      return (
        <Box component="dl" sx={{ m: 0, display: "grid", gridTemplateColumns: { xs: "minmax(0, 1fr)", sm: "minmax(8rem, max-content) minmax(0, 1fr)" }, columnGap: 3, rowGap: { xs: 0.25, sm: 1 } }}>
          {element.items.map((fact, at) => (
            <Fragment key={at}>
              <Typography component="dt" variant="body2" color="text.secondary">
                {fact.label}
              </Typography>
              <Box component="dd" sx={{ m: 0, mb: { xs: 1, sm: 0 }, minInlineSize: 0, overflowWrap: "anywhere" }}>
                <Inline element={fact.value} />
              </Box>
            </Fragment>
          ))}
        </Box>
      );
    case "table":
      return <Cells element={element} />;
    case "form":
      return <ViewForm element={element} />;
    case "section":
      return carded ? (
        <SectionCard title={element.title} lead={element.about}>
          <Stack spacing={2}>
            <Elements body={element.body} level={under(level)} />
          </Stack>
        </SectionCard>
      ) : (
        <Stack component="section" spacing={1.5} aria-label={element.title}>
          <Typography variant={level === 2 ? "h3" : "h4"} component={`h${level}`}>
            {element.title}
          </Typography>
          {element.about ? (
            <Typography variant="body2" color="text.secondary">
              {element.about}
            </Typography>
          ) : null}
          <Elements body={element.body} level={under(level)} />
        </Stack>
      );
    case "columns":
      return (
        <Box sx={{ display: "grid", gap: 3, alignItems: "start", gridTemplateColumns: "repeat(auto-fit, minmax(min(100%, 16rem), 1fr))" }}>
          {element.columns.map((column, at) => (
            <Stack key={at} spacing={carded ? 3 : 1.5} sx={{ minInlineSize: 0 }}>
              {carded ? <Groups body={column} level={level} /> : <Elements body={column} level={level} />}
            </Stack>
          ))}
        </Box>
      );
    default:
      return null;
  }
}

/** An element that fits on a line. */
export function Inline({ element }: { readonly element: ViewElement }) {
  const { t, date, relative, calendarDay, number } = useI18n();
  switch (element.kind) {
    case "text": {
      const style = element.style ?? "normal";
      return (
        <Box component="span" sx={{ overflowWrap: "anywhere", fontWeight: style === "strong" || style === "large" ? 600 : undefined, color: style === "quiet" ? "text.secondary" : undefined }}>
          {element.text}
        </Box>
      );
    }
    case "number":
      return number(element.value);
    case "moment":
      return (
        <Box component="time" sx={{ whiteSpace: "nowrap" }} dateTime={element.at} title={element.told === "relative" ? date(element.at) : undefined}>
          {element.told === "relative" ? relative(element.at) : date(element.at)}
        </Box>
      );
    case "day":
      return (
        <Box component="time" sx={{ whiteSpace: "nowrap" }} dateTime={element.on}>
          {calendarDay(`${element.on}T00:00:00Z`)}
        </Box>
      );
    case "badge":
      return <StatusBadge label={element.text} tone={BADGES[element.tone ?? "neutral"]} />;
    case "progress": {
      const done = element.of > 0 ? Math.min(100, Math.max(0, (element.value / element.of) * 100)) : 0;
      return (
        <Stack component="span" sx={{ minInlineSize: "8rem", gap: 0.5 }}>
          <Typography component="span" variant="body2" sx={{ display: "flex", justifyContent: "space-between", gap: 2 }}>
            <span>{element.label}</span>
            <Box component="span" sx={{ color: "text.secondary" }}>
              {t("plugins.view.progress", { value: number(element.value), of: number(element.of) })}
            </Box>
          </Typography>
          <LinearProgress variant="determinate" value={done} aria-label={element.label} />
        </Stack>
      );
    }
    case "link":
      return <Address to={element.to}>{element.text}</Address>;
    case "button":
      return <Press element={element} />;
    case "row":
      return (
        <Stack component="span" direction="row" sx={{ alignItems: "center", flexWrap: "wrap", columnGap: 1.5, rowGap: 1 }}>
          {element.items.map((item, at) => (
            <Inline key={at} element={item} />
          ))}
        </Stack>
      );
    default:
      return null;
  }
}

/** A link: to a page of the campus, or to another site, which opens apart and says so. */
function Address({ to, children }: { readonly to: string; readonly children: ReactNode }) {
  const { t } = useI18n();
  if (to.startsWith("/")) {
    return (
      <Link component={NextLink} href={to} prefetch={false}>
        {children}
      </Link>
    );
  }
  return (
    <Link href={to} target="_blank" rel="noopener noreferrer nofollow" title={hostOf(to)} sx={{ display: "inline-flex", alignItems: "center", gap: 0.5 }}>
      {children}
      <Icon name="open_in_new" size="small" />
      <VisuallyHidden>{t("plugins.view.apart", { site: hostOf(to) })}</VisuallyHidden>
    </Link>
  );
}

/** The site an address leads to. */
function hostOf(address: string): string {
  try {
    return new URL(address).host;
  } catch {
    return address;
  }
}

/** The look of a button for each weight. */
const WEIGHTS = { main: { variant: "filled" }, normal: { variant: "tonal" }, quiet: { variant: "text" }, danger: { variant: "outlined", tone: "danger" } } as const;

/** Something to press, which asks first when the plugin says so. */
function Press({ element }: { readonly element: Of<"button"> }) {
  const { t } = useI18n();
  const id = useId();
  const view = useView();
  const [asking, setAsking] = useState(false);
  const press = () => view.press(element.press, id);
  const look = WEIGHTS[element.weight ?? "normal"];
  return (
    <>
      <Button size="small" {...look} disabled={Boolean(element.disabled) || view.disabled || (view.busy && view.pressed !== id)} busy={view.pressed === id && !asking} onClick={() => (element.confirm ? setAsking(true) : void press())}>
        {element.text}
      </Button>
      {element.confirm ? (
        <ConfirmDialog
          open={asking}
          title={element.confirm.title}
          confirmLabel={element.text}
          cancelLabel={t("action.cancel")}
          tone={element.weight === "danger" ? "danger" : "primary"}
          busy={view.pressed === id}
          onConfirm={() => void press().then(() => setAsking(false))}
          onClose={() => setAsking(false)}
        >
          <Box sx={{ whiteSpace: "pre-line" }}>{element.confirm.text}</Box>
        </ConfirmDialog>
      ) : null}
    </>
  );
}

/** An image of the plugin; what it shows, when it cannot be read. */
function Picture({ element }: { readonly element: Of<"image"> }) {
  const link = useView().images[element.file];
  const [lost, setLost] = useState(false);
  if (link && !lost) return <Box component="img" src={link} alt={element.alt} onError={() => setLost(true)} sx={{ display: "block", maxInlineSize: "100%", blockSize: "auto", borderRadius: "var(--k-shape-medium)" }} />;
  return element.alt ? <EmptyState compact icon="hide_image" message={element.alt} /> : null;
}

/** Things under one another, each with where it leads and what goes at its end. */
function Things({ element }: { readonly element: Of<"list"> }) {
  if (!element.items.length) return element.empty ? <EmptyState compact icon="inbox" message={element.empty} /> : null;
  return (
    <div>
      <RowList>
        {element.items.map((item, at) => (
          <Row
            key={at}
            title={
              <>
                {element.ordered ? `${at + 1}. ` : null}
                {item.to ? <Address to={item.to}>{item.text}</Address> : item.text}
              </>
            }
            meta={item.about}
            actions={item.end?.length ? <Ends items={item.end} /> : undefined}
          />
        ))}
      </RowList>
      <Pages pages={element.pages} />
    </div>
  );
}

/** What goes at the end of a thing. */
function Ends({ items }: { readonly items: readonly ViewElement[] }) {
  return (
    <Stack direction="row" sx={{ alignItems: "center", flexWrap: "wrap", gap: 1 }}>
      {items.map((item, at) => (
        <Inline key={at} element={item} />
      ))}
    </Stack>
  );
}

/** Rows and columns; the first cell of a row names it. */
function Cells({ element }: { readonly element: Of<"table"> }) {
  if (!element.rows.length && element.empty) return <EmptyState compact icon="inbox" message={element.empty} />;
  const align = (at: number) => (element.columns[at]?.figures ? "right" : "left");
  return (
    <div>
      <ScrollRegion label={element.label}>
        <Table size="small" aria-label={element.label}>
          <TableHead>
            <TableRow>
              {element.columns.map((column, at) => (
                <TableCell key={at} align={align(at)}>
                  {column.label}
                </TableCell>
              ))}
            </TableRow>
          </TableHead>
          <TableBody>
            {element.rows.map((row, at) => (
              <TableRow key={at} hover>
                {row.map((cell, place) => (
                  <TableCell key={place} align={align(place)} {...(place === 0 ? { component: "th", scope: "row" } : {})}>
                    <Inline element={cell} />
                  </TableCell>
                ))}
              </TableRow>
            ))}
          </TableBody>
        </Table>
      </ScrollRegion>
      <Pages pages={element.pages} />
    </div>
  );
}

/** The way to the pages before and after; a way that is not there cannot be taken. */
function Pages({ pages }: { readonly pages: Of<"list">["pages"] }) {
  const { t } = useI18n();
  const id = useId();
  const view = useView();
  if (!pages) return null;
  const way = (label: string, icon: string, press: ViewPress | null | undefined) => (
    <IconButton size="small" aria-label={label} disabled={!press || view.busy || view.disabled} onClick={() => press && void view.press(press, id)}>
      <Icon name={icon} />
    </IconButton>
  );
  return (
    <Stack direction="row" spacing={0.5} sx={{ alignItems: "center", justifyContent: "flex-end", mt: 1.5, pt: 1, borderTop: 1, borderColor: "divider" }}>
      {pages.text ? (
        <Typography variant="caption" color="text.secondary" aria-live="polite" sx={{ mr: 1 }}>
          {pages.text}
        </Typography>
      ) : null}
      {way(t("plugins.view.previous"), "chevron_left", pages.previous)}
      {way(t("plugins.view.next"), "chevron_right", pages.next)}
    </Stack>
  );
}
