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
 * How the catalogue of the campus looks: the filters it offers, the fields its cards show and the orders it offers,
 * each a list in order taken from the attributes of a course and the public custom fields of courses, saved together
 * or put back to what applies without the campus setting it.
 */

import FormControlLabel from "@mui/material/FormControlLabel";
import IconButton from "@mui/material/IconButton";
import Stack from "@mui/material/Stack";
import Switch from "@mui/material/Switch";
import Tooltip from "@mui/material/Tooltip";
import Typography from "@mui/material/Typography";
import { useRouter } from "next/navigation";
import { useState } from "react";

import { Button, ChangesBar, Icon, RowList, Row, SectionCard, SelectField, StatusBadge, useToast } from "@kampus/ui";

import { browserApi } from "../../../api/browser";
import { ApiError } from "../../../api/problem";
import { useI18n } from "../../../i18n/I18nProvider";
import { LISTS, type CatalogueConfigView, type ConfigEntry, type ListName, type PublicField } from "./types";

/** The attributes of a course each list takes, in the order they are offered. */
const ATTRIBUTES: Readonly<Record<ListName, readonly string[]>> = {
  facets: ["category", "state", "language"],
  card: ["code", "starts", "ends", "language"],
  sorts: ["name", "code", "starts", "newest"],
};

/** The types of custom field each list takes. */
const TYPES: Readonly<Record<ListName, (type: string) => boolean>> = {
  facets: (type) => ["choice", "choices", "boolean"].includes(type),
  card: (type) => type !== "account",
  sorts: (type) => ["integer", "date", "text"].includes(type),
};

/** The icon of each list. */
const ICONS: Readonly<Record<ListName, string>> = { facets: "filter_list", card: "view_list", sorts: "sort" };

/** What identifies an entry within its list. */
const keyOf = (entry: ConfigEntry) => entry.field ?? `attribute:${entry.attribute}`;

/** The props of `CatalogueSettings`. */
export interface CatalogueSettingsProps {
  readonly campus: string;
  readonly config: CatalogueConfigView;
  /** The public custom fields of courses of the campus. */
  readonly fields: readonly PublicField[];
}

/** The lists as the editor holds them. */
type Draft = Readonly<Record<ListName, readonly ConfigEntry[]>>;

/** The lists of a configuration as written. */
function draftOf(config: CatalogueConfigView): Draft {
  const entries = (name: ListName) => config[name].entries.map((e) => ({ field: e.field ?? null, attribute: e.attribute ?? null, descending: e.descending }));
  return { facets: entries("facets"), card: entries("card"), sorts: entries("sorts") };
}

/** `<CatalogueSettings campus={campus} config={config} fields={fields} />` */
export function CatalogueSettings({ campus, config, fields }: CatalogueSettingsProps) {
  const { t } = useI18n();
  const router = useRouter();
  const toast = useToast();
  const [base, setBase] = useState<Draft>(() => draftOf(config));
  const [draft, setDraft] = useState<Draft>(base);
  const [adding, setAdding] = useState<Readonly<Record<ListName, string>>>({ facets: "", card: "", sorts: "" });
  const [busy, setBusy] = useState(false);
  const dirty = JSON.stringify(draft) !== JSON.stringify(base);
  const own = LISTS.some((name) => config[name].from === campus);
  const address = `/courses/campuses/${campus}/catalogue/config`;
  const named = (entry: ConfigEntry) => (entry.field ? (fields.find((f) => f.id === entry.field)?.name ?? t("tracking.unknown")) : t(`admin.catalogue.attribute.${entry.attribute}`));

  async function act(run: () => Promise<CatalogueConfigView>, done: string) {
    setBusy(true);
    try {
      const next = draftOf(await run());
      setBase(next);
      setDraft(next);
      toast(done, "success");
      router.refresh();
    } catch (error) {
      toast(error instanceof ApiError && error.status === 422 ? t("admin.catalogue.invalid") : t("error.generic"), "danger");
    } finally {
      setBusy(false);
    }
  }

  const set = (name: ListName, entries: readonly ConfigEntry[]) => setDraft({ ...draft, [name]: entries });

  function move(name: ListName, index: number, by: number) {
    const next = [...draft[name]];
    const [taken] = next.splice(index, 1);
    if (!taken) return;
    next.splice(index + by, 0, taken);
    set(name, next);
  }

  return (
    <Stack spacing={2.5} sx={{ pb: 10 }}>
      {LISTS.map((name) => {
        const list = draft[name];
        const taken = new Set(list.map(keyOf));
        const options = [
          ...ATTRIBUTES[name].filter((a) => !taken.has(`attribute:${a}`)).map((a) => ({ value: `attribute:${a}`, label: t(`admin.catalogue.attribute.${a}`), group: t("admin.catalogue.own") })),
          ...fields.filter((f) => TYPES[name](f.type) && !taken.has(f.id)).map((f) => ({ value: f.id, label: f.name, group: t("admin.catalogue.custom") })),
        ];
        return (
          <SectionCard key={name} icon={ICONS[name]} title={t(`admin.catalogue.${name}`)} lead={t(`admin.catalogue.${name}.lead`)} actions={config[name].from === campus ? null : <StatusBadge tone="neutral" label={t("admin.catalogue.inherited")} />}>
            <Stack spacing={2}>
              {list.length ? (
                <RowList label={t(`admin.catalogue.${name}`)}>
                  {list.map((entry, index) => (
                    <Row
                      key={keyOf(entry)}
                      icon={entry.field ? "edit_note" : ICONS[name]}
                      title={named(entry)}
                      meta={name === "sorts" && index === 0 ? t("admin.catalogue.sorts.first") : undefined}
                      actions={
                        <Stack direction="row" sx={{ alignItems: "center" }}>
                          {name === "sorts" ? (
                            <FormControlLabel
                              control={<Switch size="small" checked={entry.descending} onChange={(event) => set(name, list.map((e, i) => (i === index ? { ...e, descending: event.target.checked } : e)))} />}
                              label={t("admin.catalogue.descending")}
                              sx={{ mr: 1 }}
                            />
                          ) : null}
                          <Tooltip title={t("admin.templates.up")}>
                            <span>
                              <IconButton size="small" aria-label={t("admin.templates.up.of", { name: named(entry) })} disabled={index === 0} onClick={() => move(name, index, -1)}>
                                <Icon name="arrow_upward" size="small" />
                              </IconButton>
                            </span>
                          </Tooltip>
                          <Tooltip title={t("admin.templates.down")}>
                            <span>
                              <IconButton size="small" aria-label={t("admin.templates.down.of", { name: named(entry) })} disabled={index === list.length - 1} onClick={() => move(name, index, 1)}>
                                <Icon name="arrow_downward" size="small" />
                              </IconButton>
                            </span>
                          </Tooltip>
                          <Tooltip title={t("admin.catalogue.remove")}>
                            <IconButton size="small" aria-label={t("admin.catalogue.remove.of", { name: named(entry) })} onClick={() => set(name, list.filter((_, i) => i !== index))}>
                              <Icon name="delete" size="small" />
                            </IconButton>
                          </Tooltip>
                        </Stack>
                      }
                    />
                  ))}
                </RowList>
              ) : (
                <Typography color="text.secondary">{t("admin.catalogue.empty")}</Typography>
              )}
              {options.length ? (
                <Stack direction={{ xs: "column", sm: "row" }} spacing={1.5} sx={{ alignItems: { sm: "flex-end" } }}>
                  <SelectField label={t(`admin.catalogue.${name}.add`)} width="medium" value={adding[name]} onChange={(value) => setAdding({ ...adding, [name]: value })} options={[{ value: "", label: t("tracking.field.choose") }, ...options]} />
                  <Button
                    variant="outlined"
                    icon="add"
                    disabled={!adding[name]}
                    onClick={() => {
                      const value = adding[name];
                      set(name, [...list, value.startsWith("attribute:") ? { field: null, attribute: value.slice("attribute:".length), descending: false } : { field: value, attribute: null, descending: false }]);
                      setAdding({ ...adding, [name]: "" });
                    }}
                  >
                    {t("admin.templates.add.one")}
                  </Button>
                </Stack>
              ) : null}
            </Stack>
          </SectionCard>
        );
      })}
      {own ? (
        <Stack direction="row">
          <Button variant="text" icon="restart_alt" disabled={busy} onClick={() => void act(() => browserApi<CatalogueConfigView>(address, { method: "DELETE" }), t("admin.catalogue.restored"))}>
            {t("admin.catalogue.restore")}
          </Button>
        </Stack>
      ) : null}
      <ChangesBar
        open={dirty}
        label={t("admin.page.catalogue")}
        message={t("changes.unsaved")}
        saveLabel={t("admin.templates.save")}
        discardLabel={t("changes.discard")}
        busy={busy}
        onSave={() => void act(() => browserApi<CatalogueConfigView>(address, { method: "PUT", body: draft }), t("admin.catalogue.saved"))}
        onDiscard={() => setDraft(base)}
      />
    </Stack>
  );
}
