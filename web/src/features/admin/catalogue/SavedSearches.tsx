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
 * The saved searches the catalogue of the campus offers: each a name with the text, the categories, the states, the
 * order and the layout it starts from; added in a dialog, put in order and deleted.
 */

import IconButton from "@mui/material/IconButton";
import Stack from "@mui/material/Stack";
import Tooltip from "@mui/material/Tooltip";
import Typography from "@mui/material/Typography";
import { useState } from "react";

import { Button, ConfirmDialog, Icon, moved, MultiSelectField, OrderButtons, RowList, Row, SectionCard, SelectField, type SelectOption, TextField } from "@kampus/ui";

import { browserApi, versioned } from "../../../api/browser";
import { useI18n } from "../../../i18n/I18nProvider";
import { FormDialog } from "../../shell/FormDialog";
import { useAction } from "../../shell/useAction";
import { codeOf } from "../code";
import type { SavedSearchView } from "./types";

/** The states a saved search may narrow to. */
const STATES = ["published", "archived", "draft"] as const;

/** The props of `SavedSearches`. */
export interface SavedSearchesProps {
  readonly campus: string;
  readonly searches: readonly SavedSearchView[];
  /** The categories of the campus, by id. */
  readonly categories: readonly SelectOption[];
  /** The orders the catalogue offers, by code. */
  readonly sorts: readonly SelectOption[];
}

/** What the dialog of a new saved search holds. */
interface Draft {
  readonly name: string;
  readonly q: string;
  readonly categories: readonly string[];
  readonly states: readonly string[];
  readonly sort: string;
  readonly view: string;
}

/** An empty dialog. */
const EMPTY: Draft = { name: "", q: "", categories: [], states: [], sort: "", view: "" };

/** `<SavedSearches campus={campus} searches={searches} categories={…} sorts={…} />` */
export function SavedSearches({ campus, searches, categories, sorts }: SavedSearchesProps) {
  const { t, or, language } = useI18n();
  const { busy, run, problems, forget } = useAction({ refresh: true, words: { "409": t("admin.catalogue.searches.taken"), "422": t("admin.catalogue.invalid") } });
  const [adding, setAdding] = useState<Draft | null>(null);
  const [removing, setRemoving] = useState<SavedSearchView | null>(null);
  const labelOf = (search: SavedSearchView) => (search.labels as Record<string, string>)[language] ?? Object.values(search.labels as Record<string, string>)[0] ?? search.code;
  const order = (code: string, label: string) => or(`sort.${code}`, label);

  const move = (index: number, by: number) =>
    run(() => browserApi(`/courses/campuses/${campus}/saved-searches/order`, { method: "PUT", body: { searches: moved(searches.map((s) => s.id), index, by) } }), { done: t("admin.templates.moved") });

  const add = () =>
    adding &&
    run(
      async () => {
        const { name, q, categories: chosen, states, sort, view } = adding;
        await browserApi(`/courses/campuses/${campus}/saved-searches`, {
          method: "POST",
          body: { code: codeOf(name, "search"), labels: { [language]: name.trim() }, q: q.trim(), categories: chosen, states, fields: {}, sort: sort || null, descending: false, view: view || null, size: null },
        });
        setAdding(null);
      },
      { done: t("admin.catalogue.searches.added") },
    );

  /** What a saved search starts from, told in a line. */
  const about = (search: SavedSearchView) =>
    [
      search.q ? t("admin.catalogue.searches.about.q", { q: search.q }) : null,
      search.categories.length ? t("admin.catalogue.searches.about.categories", { n: search.categories.length }) : null,
      search.states.length ? search.states.map((s) => t(`coursestate.${s}`)).join(", ") : null,
    ]
      .filter(Boolean)
      .join(" · ") || t("admin.catalogue.searches.about.all");

  return (
    <SectionCard
      icon="search"
      title={t("admin.catalogue.searches")}
      lead={t("admin.catalogue.searches.lead")}
      actions={
        <Button variant="outlined" icon="add" onClick={() => setAdding(EMPTY)}>
          {t("admin.catalogue.searches.add")}
        </Button>
      }
    >
      {searches.length ? (
        <RowList label={t("admin.catalogue.searches")}>
          {searches.map((search, index) => (
            <Row
              key={search.id}
              icon="search"
              title={labelOf(search)}
              meta={about(search)}
              actions={
                <Stack direction="row">
                  <OrderButtons index={index} count={searches.length} disabled={busy} onMove={(by) => void move(index, by)} labels={{ up: t("admin.templates.up"), down: t("admin.templates.down") }} names={{ up: t("admin.templates.up.of", { name: labelOf(search) }), down: t("admin.templates.down.of", { name: labelOf(search) }) }} />
                  <Tooltip title={t("admin.catalogue.remove")}>
                    <IconButton size="small" aria-label={t("admin.catalogue.remove.of", { name: labelOf(search) })} onClick={() => setRemoving(search)}>
                      <Icon name="delete" size="small" />
                    </IconButton>
                  </Tooltip>
                </Stack>
              }
            />
          ))}
        </RowList>
      ) : (
        <Typography color="text.secondary">{t("admin.catalogue.searches.none")}</Typography>
      )}
      <FormDialog open={adding !== null} title={t("admin.catalogue.searches.add")} submit={t("admin.templates.add.one")} icon="add" busy={busy} ready={Boolean(adding?.name.trim())} onSubmit={() => void add()} onClose={() => setAdding(null)}>
        {adding ? (
          <>
            <TextField label={t("admin.templates.name")} required autoFocus value={adding.name} error={problems["labels"] ?? problems["code"]} onChange={(event) => (forget(), setAdding({ ...adding, name: event.target.value }))} />
            <TextField label={t("admin.catalogue.searches.q")} value={adding.q} onChange={(event) => setAdding({ ...adding, q: event.target.value })} />
            <MultiSelectField label={t("admin.catalogue.searches.categories")} options={categories} value={adding.categories} onChange={(value) => setAdding({ ...adding, categories: value })} noMatch={t("tracking.prerequisites.none.found")} />
            <MultiSelectField label={t("admin.catalogue.searches.states")} options={STATES.map((s) => ({ value: s, label: t(`coursestate.${s}`) }))} value={adding.states} onChange={(value) => setAdding({ ...adding, states: value })} />
            <Stack direction={{ xs: "column", sm: "row" }} spacing={2}>
              <SelectField label={t("catalogue.sort")} width="medium" value={adding.sort} onChange={(value) => setAdding({ ...adding, sort: value })} options={[{ value: "", label: t("admin.catalogue.searches.asis") }, ...sorts.map((s) => ({ value: s.value, label: order(s.value, s.label) }))]} />
              <SelectField
                label={t("catalogue.view")}
                width="medium"
                value={adding.view}
                onChange={(value) => setAdding({ ...adding, view: value })}
                options={[
                  { value: "", label: t("admin.catalogue.searches.asis") },
                  { value: "grid", label: t("view.grid") },
                  { value: "list", label: t("view.list") },
                ]}
              />
            </Stack>
          </>
        ) : null}
      </FormDialog>
      <ConfirmDialog
        open={removing !== null}
        title={t("admin.catalogue.searches.delete")}
        confirmLabel={t("admin.catalogue.searches.delete")}
        cancelLabel={t("action.cancel")}
        tone="danger"
        busy={busy}
        onClose={() => setRemoving(null)}
        onConfirm={() => removing && void run(() => browserApi(`/courses/saved-searches/${removing.id}`, { method: "DELETE", headers: versioned(removing.version) }).then(() => setRemoving(null)), { done: t("admin.catalogue.searches.deleted") })}
      >
        {removing ? t("admin.catalogue.searches.delete.lead", { name: labelOf(removing) }) : null}
      </ConfirmDialog>
    </SectionCard>
  );
}
