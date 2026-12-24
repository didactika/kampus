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
 * The catalogue of courses: a toolbar to search, narrow by the facets its campus chose, order and choose cards or a
 * list; the saved searches it offers; the courses that match; and the pager. The server searches, counts and pages;
 * what the person asks stays in the address of the page.
 */

import Alert from "@mui/material/Alert";
import Box from "@mui/material/Box";
import Card from "@mui/material/Card";
import Chip from "@mui/material/Chip";
import LinearProgress from "@mui/material/LinearProgress";
import Stack from "@mui/material/Stack";
import Typography from "@mui/material/Typography";
import { useSearchParams } from "next/navigation";
import { useCallback, useEffect, useId, useMemo, useRef, useState } from "react";

import { Button, FilterGroup, ListToolbar, PillSelect, ViewToggle } from "@kampus/ui";

import { explain } from "../../api/explain";
import { EditableText } from "../editor/EditInPlace";
import { useI18n } from "../../i18n/I18nProvider";
import { ListPager } from "../lists/ListPager";
import { EmptyState } from "../shell/EmptyState";
import { useRead } from "../shell/useRead";
import type { CatalogueAnswer, CatalogueFacetValue } from "./catalogue";
import { CourseCard, CourseRow } from "./CourseCard";
import { FRESH, narrowing, readQuery, searchParams, writeQuery, type CatalogueQuery, type CatalogueView } from "./query";

/** The props of `CourseCatalogue`. */
export interface CourseCatalogueProps {
  /** The campus whose catalogue it is. */
  readonly campus: string;
  /** What the server found for the query the page was asked with. */
  readonly first: CatalogueAnswer;
  /** The parameters of the address the page was asked with. */
  readonly initial?: string;
  /** Its heading: a text, or one per language; the title of the catalogue when none is given. It is written in place
   * while the page that holds it is arranged. */
  readonly heading?: unknown;
  /** Whether it goes without a heading, under the head of its page. */
  readonly titleless?: boolean;
  /** Whether what the person asks is kept in the address; a widget among others does not. */
  readonly inAddress?: boolean;
  /** The layout it starts with, when the address says none; the one of the catalogue otherwise. */
  readonly view?: CatalogueView;
  /**
   * Whether it fits the height it is given, as a widget does: its heading, tools and pager stay, and only the courses
   * scroll.
   */
  readonly contained?: boolean;
  /** A link to the page of every course, for a catalogue shown as a widget. */
  readonly more?: { readonly href: string; readonly label: string };
}

/** The values of a facet as a flat list, each category under the names of those above it. */
function flat(values: readonly CatalogueFacetValue[], above = ""): { readonly value: string; readonly label: string; readonly count: number }[] {
  return values.flatMap((value) => {
    const label = above ? `${above} / ${value.label}` : value.label;
    return [{ value: value.code, label, count: value.count }, ...flat(value.children ?? [], label)];
  });
}

/** `<CourseCatalogue campus={campus} first={found} initial="q=phys" />` */
export function CourseCatalogue({ campus, first, initial = "", heading, titleless = false, inAddress = true, view, contained = false, more }: CourseCatalogueProps) {
  const { t, or, language, languageName } = useI18n();
  const address = useSearchParams().toString();
  const [query, setQuery] = useState<CatalogueQuery>(() => readQuery(new URLSearchParams(inAddress ? address : initial)));
  const headingId = useId();
  const latest = useRef(query);
  latest.current = query;

  /** Asks something else of the catalogue, kept in the address when it is the catalogue of a page. */
  const written = useRef(address);
  const ask = useCallback(
    (next: CatalogueQuery) => {
      latest.current = next;
      setQuery(next);
      if (!inAddress) return;
      written.current = writeQuery(next).toString();
      window.history.replaceState(null, "", written.current ? `?${written.current}` : window.location.pathname);
    },
    [inAddress],
  );
  /** Changes part of what is asked, from the first page. */
  const change = useCallback((next: Partial<CatalogueQuery>) => ask({ ...latest.current, page: 0, ...next }), [ask]);
  // An address reached another way, such as the link to the catalogue or going back to it, is what is asked.
  useEffect(() => {
    if (!inAddress || address === written.current) return;
    written.current = address;
    setQuery(readQuery(new URLSearchParams(address)));
  }, [address, inAddress]);

  // The server answered the first query with the page; it is asked again for any other, and what shows stays until it
  // answers.
  const wanted = searchParams(query, language).toString();
  const answered = useMemo(() => searchParams(readQuery(new URLSearchParams(initial)), language).toString(), [initial, language]);
  const { data, reading: searching, failure, again } = useRead<CatalogueAnswer>(wanted === answered ? null : `/courses/campuses/${campus}/catalogue?${wanted}`);
  const answer = wanted === answered ? first : data;
  const last = useRef(first);
  if (answer) last.current = answer;
  const found = last.current;

  const layout: CatalogueView = query.view || view || (found.view === "list" ? "list" : "grid");
  const active = narrowing(query);
  const empty = found.total === 0;
  const untouched = !query.q && !active && !query.search;
  const title = (kind: string, label: string) => (kind === "category" ? t("catalogue.category") : kind === "state" ? t("catalogue.state") : kind === "language" ? t("catalogue.language") : label);
  const said = (kind: string, value: { readonly value: string; readonly label: string }) => (kind === "state" ? t(`coursestate.${value.value}`) : kind === "language" ? languageName(value.value) : value.label);
  const order = (code: string, label: string) => or(`sort.${code}`, label);

  /** What a facet has chosen in the query, and how to choose in it. */
  function chosen(kind: string, code: string): { readonly selected: readonly string[]; readonly choose: (values: string[]) => void } {
    if (kind === "category") return { selected: query.categories, choose: (categories) => change({ categories }) };
    if (kind === "state") return { selected: query.states, choose: (states) => change({ states }) };
    if (kind === "language") return { selected: query.languages, choose: (languages) => change({ languages }) };
    const field = code.replace(/^field\./, "");
    return {
      selected: query.fields[field] ?? [],
      choose: (values) => change({ fields: Object.fromEntries(Object.entries({ ...query.fields, [field]: values }).filter(([, v]) => v.length)) }),
    };
  }

  return (
    <Box
      component="section"
      aria-labelledby={titleless ? undefined : headingId}
      aria-busy={searching}
      sx={contained ? { display: "flex", flexDirection: "column", minBlockSize: 0, "& > *": { flex: "none" } } : undefined}
    >
      <Stack direction="row" spacing={2} sx={{ alignItems: "center", justifyContent: "space-between", mb: 2 }}>
        <Stack direction="row" spacing={1.5} sx={{ alignItems: "baseline" }}>
          {titleless ? null : <EditableText id={headingId} setting="heading" value={heading} fallback={t("catalogue.title")} variant="h2" component="h2" />}
          <Typography variant="body2" color="text.secondary" aria-live="polite">
            {t("catalogue.found", { n: found.total })}
          </Typography>
        </Stack>
        {more ? (
          <Button variant="text" icon="arrow_forward" href={more.href}>
            {more.label}
          </Button>
        ) : null}
      </Stack>
      {found.searches.length ? (
        <Stack direction="row" useFlexGap role="group" aria-label={t("catalogue.searches")} sx={{ flexWrap: "wrap", gap: 1, mb: 1.5 }}>
          {found.searches.map((search) => {
            const on = query.search === search.code;
            return <Chip key={search.code} label={search.label} color={on ? "primary" : "default"} variant={on ? "filled" : "outlined"} aria-pressed={on} onClick={() => ask(on ? FRESH : { ...FRESH, search: search.code, view: query.view })} />;
          })}
        </Stack>
      ) : null}
      <ListToolbar
        search={query.q}
        onSearch={(q) => q !== query.q && change({ q })}
        searchLabel={t("catalogue.search")}
        filtersLabel={t("catalogue.filters")}
        resetLabel={t("catalogue.reset")}
        activeFilters={active}
        onReset={() => change({ categories: [], states: [], languages: [], fields: {} })}
        filters={
          <>
            {found.facets
              .filter((facet) => facet.values.length > 0)
              .map((facet) => {
                const { selected, choose } = chosen(facet.kind, facet.code);
                return <FilterGroup key={facet.code} title={title(facet.kind, facet.label)} values={flat(facet.values).map((value) => ({ ...value, label: said(facet.kind, value) }))} selected={selected} onChange={choose} />;
              })}
          </>
        }
        view={
          <>
            {found.sorts.length > 1 ? <PillSelect label={t("catalogue.sort")} icon="sort" value={found.sort} onChange={(sort) => change({ sort })} options={found.sorts.map((sort) => ({ value: sort.code, label: order(sort.code, sort.label) }))} /> : null}
            <ViewToggle
              label={t("catalogue.view")}
              value={layout}
              onChange={(next) => ask({ ...query, view: next as CatalogueView })}
              options={[
                { value: "grid", label: t("view.grid"), icon: "grid_view" },
                { value: "list", label: t("view.list"), icon: "view_list" },
              ]}
            />
          </>
        }
      />
      <Box sx={{ blockSize: 4, mb: 1 }}>{searching ? <LinearProgress aria-label={t("catalogue.searching")} /> : null}</Box>
      {failure ? (
        <Alert
          severity="error"
          sx={{ mb: 1 }}
          action={
            <Button variant="text" size="small" onClick={again}>
              {t("error.retry")}
            </Button>
          }
        >
          {explain(t, failure, {}, t("catalogue.failed"))}
        </Alert>
      ) : null}
      {found.truncated ? (
        <Typography role="status" variant="body2" sx={{ color: "warning.main", mb: 1 }}>
          {t("catalogue.truncated")}
        </Typography>
      ) : null}
      <Box sx={contained ? { flex: "1 1 auto !important", minBlockSize: 0, overflowY: "auto", p: 0.75, mx: -0.75 } : undefined}>
        {empty ? (
          <Card>
            <EmptyState
              icon="search"
              message={untouched ? t("courses.empty") : t("catalogue.nomatch")}
              action={
                untouched ? null : (
                  <Button variant="tonal" icon="filter_alt_off" onClick={() => ask({ ...FRESH, view: query.view })}>
                    {t("catalogue.reset")}
                  </Button>
                )
              }
            />
          </Card>
        ) : layout === "grid" ? (
          // As many columns as the width of the catalogue itself holds, so it fits a wide page, a column or a side.
          <Box sx={{ display: "grid", gap: 2.5, gridTemplateColumns: "repeat(auto-fill, minmax(min(100%, 280px), 1fr))" }}>
            {found.items.map((course) => (
              <CourseCard key={course.id} course={course} card={found.card} />
            ))}
          </Box>
        ) : (
          <Card sx={{ p: 1 }}>
            <Stack divider={<Box sx={{ borderBottom: 1, borderColor: "divider", mx: 1.5 }} />}>
              {found.items.map((course) => (
                <CourseRow key={course.id} course={course} card={found.card} />
              ))}
            </Stack>
          </Card>
        )}
      </Box>
      {empty ? null : (
        <ListPager
          sizes={found.sizes}
          preferred={first.size}
          total={found.total}
          page={Math.max(0, found.page - 1)}
          size={found.size}
          onPage={(next) => ask({ ...query, page: next })}
          onSize={(next) => change({ size: next })}
        />
      )}
    </Box>
  );
}
