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

import Dialog from "@mui/material/Dialog";
import DialogActions from "@mui/material/DialogActions";
import DialogContent from "@mui/material/DialogContent";
import DialogTitle from "@mui/material/DialogTitle";
import IconButton from "@mui/material/IconButton";
import Stack from "@mui/material/Stack";
import Tooltip from "@mui/material/Tooltip";
import Typography from "@mui/material/Typography";
import { useRouter } from "next/navigation";
import { useState } from "react";

import { Button, ConfirmDialog, Icon, MultiSelectField, RowList, Row, SectionCard, SelectField, type SelectOption, TextField, useToast } from "@kampus/ui";

import { browserApi } from "../../../api/browser";
import { ApiError } from "../../../api/problem";
import { useI18n } from "../../../i18n/I18nProvider";
import { codeOf } from "../templates/types";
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
  const { t, language } = useI18n();
  const router = useRouter();
  const toast = useToast();
  const [adding, setAdding] = useState<Draft | null>(null);
  const [removing, setRemoving] = useState<SavedSearchView | null>(null);
  const [busy, setBusy] = useState(false);
  const labelOf = (search: SavedSearchView) => (search.labels as Record<string, string>)[language] ?? Object.values(search.labels as Record<string, string>)[0] ?? search.code;
  const order = (code: string, label: string) => (t(`sort.${code}`) === `sort.${code}` ? label : t(`sort.${code}`));

  async function act(run: () => Promise<unknown>, done: string): Promise<boolean> {
    setBusy(true);
    try {
      await run();
      toast(done, "success");
      router.refresh();
      return true;
    } catch (error) {
      toast(error instanceof ApiError && error.status === 409 ? t("admin.catalogue.searches.taken") : error instanceof ApiError && error.status === 422 ? t("admin.catalogue.invalid") : t("error.generic"), "danger");
      return false;
    } finally {
      setBusy(false);
    }
  }

  function move(index: number, by: number) {
    const ids = searches.map((s) => s.id);
    const [taken] = ids.splice(index, 1);
    if (!taken) return;
    ids.splice(index + by, 0, taken);
    void act(() => browserApi(`/courses/campuses/${campus}/saved-searches/order`, { method: "PUT", body: { searches: ids } }), t("admin.templates.moved"));
  }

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
                  <Tooltip title={t("admin.templates.up")}>
                    <span>
                      <IconButton size="small" aria-label={t("admin.templates.up.of", { name: labelOf(search) })} disabled={busy || index === 0} onClick={() => move(index, -1)}>
                        <Icon name="arrow_upward" size="small" />
                      </IconButton>
                    </span>
                  </Tooltip>
                  <Tooltip title={t("admin.templates.down")}>
                    <span>
                      <IconButton size="small" aria-label={t("admin.templates.down.of", { name: labelOf(search) })} disabled={busy || index === searches.length - 1} onClick={() => move(index, 1)}>
                        <Icon name="arrow_downward" size="small" />
                      </IconButton>
                    </span>
                  </Tooltip>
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
      <Dialog open={adding !== null} onClose={() => !busy && setAdding(null)} fullWidth maxWidth="sm">
        <DialogTitle>{t("admin.catalogue.searches.add")}</DialogTitle>
        <DialogContent>
          {adding ? (
            <Stack spacing={2} sx={{ pt: 1 }}>
              <TextField label={t("admin.templates.name")} required value={adding.name} onChange={(event) => setAdding({ ...adding, name: event.target.value })} />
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
            </Stack>
          ) : null}
        </DialogContent>
        <DialogActions>
          <Button variant="text" disabled={busy} onClick={() => setAdding(null)}>
            {t("changes.discard")}
          </Button>
          <Button
            variant="filled"
            icon="add"
            busy={busy}
            disabled={!adding?.name.trim()}
            onClick={() =>
              adding &&
              void act(
                () =>
                  browserApi(`/courses/campuses/${campus}/saved-searches`, {
                    method: "POST",
                    body: { code: codeOf(adding.name), labels: { [language]: adding.name.trim() }, q: adding.q.trim(), categories: adding.categories, states: adding.states, fields: {}, sort: adding.sort || null, descending: false, view: adding.view || null, size: null },
                  }),
                t("admin.catalogue.searches.added"),
              ).then((ok) => ok && setAdding(null))
            }
          >
            {t("admin.templates.add.one")}
          </Button>
        </DialogActions>
      </Dialog>
      <ConfirmDialog
        open={removing !== null}
        title={t("admin.catalogue.searches.delete")}
        confirmLabel={t("admin.catalogue.searches.delete")}
        cancelLabel={t("changes.discard")}
        tone="danger"
        busy={busy}
        onClose={() => setRemoving(null)}
        onConfirm={() => removing && void act(() => browserApi(`/courses/saved-searches/${removing.id}`, { method: "DELETE", headers: { "If-Match": `"${removing.version}"` } }), t("admin.catalogue.searches.deleted")).then((ok) => ok && setRemoving(null))}
      >
        {removing ? t("admin.catalogue.searches.delete.lead", { name: labelOf(removing) }) : null}
      </ConfirmDialog>
    </SectionCard>
  );
}
