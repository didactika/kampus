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
 * The menus of the campus, the main one and the one of the foot: their items with a label in each installed language
 * and where they lead, moved by dragging them or with their buttons, with one level of items under an item; saved from
 * the floating bar, or taken back to the menu above.
 */

import Box from "@mui/material/Box";
import IconButton from "@mui/material/IconButton";
import Stack from "@mui/material/Stack";
import Tab from "@mui/material/Tab";
import Tabs from "@mui/material/Tabs";
import Tooltip from "@mui/material/Tooltip";
import Typography from "@mui/material/Typography";
import Link from "next/link";
import { useRouter } from "next/navigation";
import { useMemo, useState } from "react";

import { Button, ChangesBar, Icon, SectionCard, TextField, useToast } from "@kampus/ui";

import { browserApi } from "../../../api/browser";
import type { MenuItem } from "../../../api/types";
import { useI18n } from "../../../i18n/I18nProvider";
import { PageHeader } from "../../shell/PageHeader";
import { useLeaveGuard } from "../../shell/LeaveGuard";

/** The menus the page edits. */
const MENU_KINDS = ["customise.main", "customise.footer"] as const;

/** An item being edited: its labels by language, its target, its permission and the items under it. */
interface Draft {
  readonly key: string;
  readonly labels: Readonly<Record<string, string>>;
  readonly target: string;
  readonly permission: string | null;
  readonly children: readonly Draft[];
}

/** A key for an item while it is edited. */
let counter = 0;
const keyed = () => `item-${(counter += 1)}`;

/** An item of the server as a draft; a label kept in no language is taken as written in the first one given. */
function draftOf(item: MenuItem, first: string): Draft {
  const labels: Record<string, string> = { ...(item.labels as Record<string, string>) };
  if (!Object.values(labels).length) labels[first] = item.label;
  return { key: keyed(), labels, target: item.target, permission: item.permission ?? null, children: (item.children ?? []).map((child) => draftOf(child, first)) };
}

/** A draft as the server takes it. */
function itemOf(draft: Draft): Omit<MenuItem, "children"> & { readonly children: unknown[] } {
  const labels: Record<string, string> = {};
  for (const [language, text] of Object.entries(draft.labels)) if (text.trim()) labels[language] = text.trim();
  return { label: Object.values(labels)[0] ?? "", labels, target: draft.target.trim(), permission: draft.permission, children: draft.children.map(itemOf) };
}

/** The props of `MenusEditor`. */
export interface MenusEditorProps {
  readonly scope: string;
  readonly kind: string;
  readonly items: readonly MenuItem[];
  /** Whether the campus sets this menu itself. */
  readonly own: boolean;
}

/** `<MenusEditor scope={campus} kind="customise.main" items={items} own />` */
export function MenusEditor({ scope, kind, items, own }: MenusEditorProps) {
  const { t, language: reader, languages } = useI18n();
  const router = useRouter();
  const toast = useToast();
  const languageName = (code: string) => (new Intl.DisplayNames([reader], { type: "language" }).of(code) ?? code).toLocaleLowerCase(reader);
  const start = useMemo(() => items.map((item) => draftOf(item, languages[0] ?? "en")), [items, languages]);
  const [drafts, setDrafts] = useState<readonly Draft[]>(start);
  const [dragged, setDragged] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const dirty = JSON.stringify(drafts.map(itemOf)) !== JSON.stringify(start.map(itemOf));
  const guard = useLeaveGuard(dirty);
  const invalid = drafts.some(function bad(d): boolean {
    return !Object.values(d.labels).some((v) => v.trim()) || !/^(\/|https?:\/\/)/.test(d.target.trim()) || d.children.some(bad);
  });

  const update = (key: string, change: (d: Draft) => Draft | null) =>
    setDrafts((current) =>
      current.flatMap((d) => {
        if (d.key === key) {
          const next = change(d);
          return next ? [next] : [];
        }
        return [{ ...d, children: d.children.flatMap((c) => { if (c.key !== key) return [c]; const next = change(c); return next ? [next] : []; }) }];
      }),
    );
  const move = (list: readonly Draft[], from: number, to: number) => {
    const next = [...list];
    const [taken] = next.splice(from, 1);
    next.splice(to, 0, taken!);
    return next;
  };

  async function save() {
    setBusy(true);
    try {
      await browserApi(`/customise/scopes/${scope}/menus/${kind}`, { method: "PUT", body: { items: drafts.map(itemOf), locked: false } });
      toast(t("admin.menus.saved"), "success");
      router.refresh();
    } catch {
      toast(t("admin.menus.failed"), "danger");
    } finally {
      setBusy(false);
    }
  }

  async function reset() {
    setBusy(true);
    try {
      await browserApi(`/customise/scopes/${scope}/menus/${kind}`, { method: "DELETE" });
      toast(t("admin.reset.done"), "success");
      router.refresh();
    } catch {
      toast(t("error.generic"), "danger");
    } finally {
      setBusy(false);
    }
  }

  const fields = (draft: Draft, depth: number, index: number, siblings: readonly Draft[], setSiblings: (next: readonly Draft[]) => void) => (
    <Box
      key={draft.key}
      draggable
      onDragStart={() => setDragged(draft.key)}
      onDragOver={(event) => event.preventDefault()}
      onDrop={() => {
        const from = siblings.findIndex((s) => s.key === dragged);
        if (from >= 0 && from !== index) setSiblings(move(siblings, from, index));
        setDragged(null);
      }}
      sx={{ border: 1, borderColor: dragged === draft.key ? "primary.main" : "divider", borderRadius: 3, p: 2, ml: depth * 4, bgcolor: "background.paper" }}
    >
      <Stack direction="row" spacing={1} sx={{ alignItems: "flex-start" }}>
        <Box sx={{ color: "text.secondary", cursor: "grab", pt: 3.5 }} aria-hidden>
          <Icon name="drag_indicator" size="small" />
        </Box>
        <Box sx={{ flex: 1, display: "grid", gap: 1.5, gridTemplateColumns: { xs: "1fr", md: `repeat(${languages.length}, minmax(0, 1fr))` } }}>
          {languages.map((language) => (
            <TextField
              key={language}
              label={t("admin.menus.label", { language: languageName(language) })}
              value={draft.labels[language] ?? ""}
              onChange={(event) => update(draft.key, (d) => ({ ...d, labels: { ...d.labels, [language]: event.target.value } }))}
            />
          ))}
          <Box sx={{ gridColumn: "1 / -1" }}>
            <TextField label={t("admin.menus.target")} hint={t("admin.menus.target.hint")} width="long" value={draft.target} onChange={(event) => update(draft.key, (d) => ({ ...d, target: event.target.value }))} />
          </Box>
        </Box>
        <Stack direction="row" sx={{ pt: 3 }}>
          <Tooltip title={t("admin.menus.up")}>
            <span>
              <IconButton aria-label={t("admin.menus.up")} disabled={index === 0} onClick={() => setSiblings(move(siblings, index, index - 1))}>
                <Icon name="arrow_upward" size="small" />
              </IconButton>
            </span>
          </Tooltip>
          <Tooltip title={t("admin.menus.down")}>
            <span>
              <IconButton aria-label={t("admin.menus.down")} disabled={index === siblings.length - 1} onClick={() => setSiblings(move(siblings, index, index + 1))}>
                <Icon name="arrow_downward" size="small" />
              </IconButton>
            </span>
          </Tooltip>
          {depth === 0 ? (
            <Tooltip title={t("admin.menus.child")}>
              <IconButton aria-label={t("admin.menus.child")} onClick={() => update(draft.key, (d) => ({ ...d, children: [...d.children, { key: keyed(), labels: {}, target: "/", permission: null, children: [] }] }))}>
                <Icon name="add_row_above" size="small" />
              </IconButton>
            </Tooltip>
          ) : null}
          <Tooltip title={t("admin.menus.remove")}>
            <IconButton aria-label={t("admin.menus.remove")} onClick={() => update(draft.key, () => null)}>
              <Icon name="delete" size="small" />
            </IconButton>
          </Tooltip>
        </Stack>
      </Stack>
      {draft.children.length ? (
        <Stack spacing={1.5} sx={{ mt: 1.5 }}>
          {draft.children.map((child, i) => fields(child, 1, i, draft.children, (next) => update(draft.key, (d) => ({ ...d, children: next }))))}
        </Stack>
      ) : null}
    </Box>
  );

  return (
    <Stack spacing={2.5}>
      <PageHeader
        title={t("admin.page.menus")}
        lead={t("admin.page.menus.lead")}
        actions={
          own ? (
            <Button variant="outlined" icon="restart_alt" busy={busy} onClick={() => void reset()}>
              {t("admin.menus.reset")}
            </Button>
          ) : undefined
        }
      />
      <Tabs value={kind} aria-label={t("admin.page.menus")}>
        {MENU_KINDS.map((k) => (
          <Tab key={k} value={k} component={Link} href={`?kind=${k}`} label={t(`admin.menus.kind.${k}`)} />
        ))}
      </Tabs>
      <SectionCard title={t(`admin.menus.kind.${kind}`)} lead={t(`admin.menus.kind.${kind}.lead`)}>
        <Stack spacing={1.5}>
          {drafts.length ? (
            drafts.map((draft, index) => fields(draft, 0, index, drafts, setDrafts))
          ) : (
            <Typography color="text.secondary">{t("admin.menus.empty")}</Typography>
          )}
          <Box>
            <Button variant="outlined" icon="add" onClick={() => setDrafts((current) => [...current, { key: keyed(), labels: {}, target: "/", permission: null, children: [] }])}>
              {t("admin.menus.add")}
            </Button>
          </Box>
        </Stack>
      </SectionCard>
      <ChangesBar
        open={dirty}
        label={t("admin.page.menus")}
        message={t("changes.unsaved")}
        saveLabel={t("admin.menus.save")}
        discardLabel={t("changes.discard")}
        busy={busy}
        onSave={() => (invalid ? toast(t("admin.menus.invalid"), "danger") : void save())}
        onDiscard={() => setDrafts(start)}
      />
      {guard}
    </Stack>
  );
}
