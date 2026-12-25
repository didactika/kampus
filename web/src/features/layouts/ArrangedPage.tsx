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
 * A page of widgets on a grid, such as the home of a campus or the page of a course. For a person who may arrange it,
 * the edit mode of the bar turns it into its editor: widgets are dragged to any cell and resized within the sizes they
 * declare, their settings open in a dialog, new ones go in the first room that holds them, and the arrangement can go
 * back to the default. Every change is saved as it is made. What only the editor needs is loaded when it opens.
 */

import Skeleton from "@mui/material/Skeleton";
import Stack from "@mui/material/Stack";
import Typography from "@mui/material/Typography";
import useMediaQuery from "@mui/material/useMediaQuery";
import { useTheme } from "@mui/material/styles";
import { useRouter } from "next/navigation";
import { lazy, Suspense, useCallback, useEffect, useRef, useState, type ReactNode } from "react";

import { Button, ConfirmDialog, useIconShapes, useToast } from "@kampus/ui";

import { browserApi } from "../../api/browser";
import { explain } from "../../api/explain";
import type { AvailableWidget, DeclaredSetting } from "../../api/types";
import { useI18n } from "../../i18n/I18nProvider";
import { settingName } from "../../i18n/names";
import { useOfferEditMode } from "../shell/EditMode";
import { useLeaveGuard } from "../shell/LeaveGuard";
import { whenOpened } from "../shell/when-opened";
import { useAction } from "../shell/useAction";
import { agrees, fall, filled, keyed, saved, withWidget, type Arranged, type PlacedWidget } from "./arrangement";
import type { Item } from "./grid/engine";
import { GridView } from "./GridView";
import { useAutosave } from "./useAutosave";

export type { PlacedWidget } from "./arrangement";

const AddWidget = whenOpened(() => import("./AddWidget").then((module) => module.AddWidget));
const WidgetFrame = lazy(() => import("./WidgetFrame").then((module) => ({ default: module.WidgetFrame })));
const GridEditor = lazy(() => import("./GridEditor").then((module) => ({ default: module.GridEditor })));
const WidgetSettings = lazy(() => import("./WidgetSettings").then((module) => ({ default: module.WidgetSettings })));

/** The grid of a page: its columns and the height of a row, in pixels. */
export interface PageGrid {
  readonly columns: number;
  readonly row: number;
}

/** The props of `ArrangedPage`. */
export interface ArrangedPageProps {
  /** The scope the page is arranged for. */
  readonly scope: string;
  /** The page kind. */
  readonly pageKind: string;
  /** Its grid. */
  readonly grid: PageGrid;
  /** Its widgets, as rendered. */
  readonly widgets: readonly PlacedWidget[];
  /** Whether the reader may arrange it. */
  readonly editable: boolean;
  /** Whether the reader may lock widgets here for the scopes below. */
  readonly lockable?: boolean;
  /** The widgets the reader may add, with their sizes on the page. */
  readonly available: readonly AvailableWidget[];
  /** Where the arrangement is read and written, when it is not the layout of the page kind in the scope. */
  readonly endpoint?: string;
  /** Whether the arrangement may be put back to what the scope inherits. */
  readonly resettable?: boolean;
  /** The editor of a widget whose content is edited where it is, by the code of the widget; the edit mode shows it in its place. */
  readonly editors?: Readonly<Record<string, ReactNode>>;
}

/** No widget has an editor of its own. */
const NONE: Readonly<Record<string, ReactNode>> = {};

/** The settings a widget declares, as the API sends them. */
const settingsOf = (widget: AvailableWidget | undefined): DeclaredSetting[] => (widget?.settings ?? []) as DeclaredSetting[];

/** `<ArrangedPage scope="…" pageKind="customise.dashboard" grid={{ columns: 12, row: 72 }} widgets={…} … />` */
export function ArrangedPage({ scope, pageKind, grid, widgets, editable, lockable = false, available, endpoint, resettable = true, editors = NONE }: ArrangedPageProps) {
  const address = endpoint ?? `/customise/scopes/${scope}/layouts/${pageKind}`;
  const { t, or } = useI18n();
  const shapes = useIconShapes();
  const router = useRouter();
  const toast = useToast();
  const { busy, run } = useAction();
  const theme = useTheme();
  const wide = useMediaQuery(theme.breakpoints.up("md"), { noSsr: true });
  // Whoever may edit what a widget holds is offered the mode, though the arrangement is not theirs to change.
  const on = useOfferEditMode(editable || Object.keys(editors).length > 0);
  const editing = on && editable;
  // The keys of the first widgets are their places, the same on the server and in the browser.
  const last = useRef(widgets.length);
  const nextKey = () => last.current++;
  const [items, setItems] = useState<readonly Arranged[]>(() => widgets.map((widget, key) => ({ key, ...widget })));
  const [adding, setAdding] = useState(false);
  const [preparing, setPreparing] = useState<AvailableWidget | null>(null);
  const [configuring, setConfiguring] = useState<number | null>(null);
  const [resetting, setResetting] = useState(false);
  const latest = useRef(items);
  latest.current = items;
  /** Whether the person changed something the server has not given back yet. */
  const ahead = useRef(false);

  const declared = (code: string) => available.find((w) => w.code === code);
  const name = (code: string) => or(`${code}.name`, code);
  const iconOf = (code: string) => (Object.hasOwn(shapes, code) ? code : declared(code)?.icon || "widgets");

  // The page follows the server each time it renders it again. An answer older than the last change only gives what
  // the widgets with nothing to show were waiting for.
  useEffect(() => {
    setItems((known) => {
      const answer = keyed(widgets, known, nextKey);
      if (ahead.current && !agrees(known, widgets)) return filled(known, answer);
      ahead.current = false;
      return answer;
    });
  }, [widgets]);

  /** Saves the arrangement as it is now; content is asked again only when a widget needs it. */
  const save = useCallback(async () => {
    const now = latest.current;
    try {
      // What a scope above locks here is theirs and is never written here.
      await browserApi(address, { method: "PUT", body: { placements: now.filter((one) => !one.placement.held).map((one) => saved(one.placement)) } });
      if (now.some((one) => one.node === null)) router.refresh();
      return true;
    } catch (failure) {
      const message = explain(t, failure, {}, t("dashboard.savefailed"));
      if (message) toast(message, "danger");
      return false;
    }
  }, [address, router, toast, t]);
  const { pending, touch, flush, drop } = useAutosave(save);

  // Leaving the mode saves what is still pending at once, then shows the page as it now is, without a reload.
  const wasEditing = useRef(editing);
  useEffect(() => {
    if (wasEditing.current && !editing) {
      void flush().then((kept) => {
        if (!kept) return;
        ahead.current = false;
        router.refresh();
      });
    }
    wasEditing.current = editing;
  }, [editing, flush, router]);

  /** Records a change of the person, to be saved. */
  const change = (update: (items: readonly Arranged[]) => Arranged[]) => {
    ahead.current = true;
    setItems(update);
    touch();
  };
  /** Records a change of one widget. */
  const changeOne = (key: number, update: (one: Arranged) => Arranged) => change((all) => all.map((one) => (one.key === key ? update(one) : one)));

  /** Moves and resizes the widgets to the rectangles of the editor; a widget whose size changed is rendered again. */
  const arrange = (rectangles: readonly Item[]) =>
    change((all) =>
      all.map((one) => {
        const to = rectangles.find((r) => r.key === one.key);
        if (!to) return one;
        const resized = to.w !== one.placement.w || to.h !== one.placement.h;
        return { ...one, placement: { ...one.placement, x: to.x, y: to.y, w: to.w, h: to.h, pinned: Boolean(to.pinned) }, node: resized ? null : one.node };
      }),
    );

  const insert = (widget: AvailableWidget, settings: Record<string, unknown>) => {
    const key = nextKey();
    change((all) => withWidget(all, key, widget, settings, grid.columns));
  };
  const lock = (key: number) => changeOne(key, (one) => ({ ...one, placement: { ...one.placement, locked: !one.placement.locked } }));
  const pin = (key: number) => change((all) => fall(all.map((one) => (one.key === key ? { ...one, placement: { ...one.placement, pinned: !one.placement.pinned } } : one))));
  const remove = (key: number) => change((all) => fall(all.filter((one) => one.key !== key)));

  const reset = () =>
    run(
      async () => {
        drop();
        await browserApi(address, { method: "DELETE" });
        ahead.current = false;
        setResetting(false);
      },
      { done: t("dashboard.restored"), refresh: true },
    );

  // A widget a page holds once is not offered again while it is on the page.
  const offered = available.filter((w) => !(w.single && items.some((one) => one.placement.widget === w.code)));
  const guard = useLeaveGuard(pending);
  const configured = items.find((one) => one.key === configuring);
  /** The shape of a widget while its content is rendered, never a message. */
  const shape = (
    <Stack spacing={1.25} sx={{ py: 1 }} role="status" aria-label={t("loading")}>
      <Skeleton variant="rounded" height={26} width="45%" animation="wave" />
      <Skeleton variant="rounded" height={64} animation="wave" />
      <Skeleton variant="rounded" height={64} animation="wave" />
    </Stack>
  );
  const rectangle = ({ key, placement: { x, y, w, h, pinned, grows } }: Arranged) => ({ key, x, y, w, h, pinned, grows });
  /** What a widget shows: its own editor while the mode is on, when it has one, and then all of it. */
  const shown = (one: Arranged) => {
    const editor = on ? editors[one.placement.widget] : undefined;
    return { ...rectangle(one), node: editor ?? one.node, live: Boolean(editor), ...(editor ? { grows: true } : {}) };
  };

  const framed = (one: Arranged) => {
    const { widget, held, locked, settings } = one.placement;
    const own = declared(widget);
    return {
      ...shown(one),
      sizes: own?.sizes,
      name: name(widget),
      icon: iconOf(widget),
      node: shown(one).node ?? shape,
      onSettings: settingsOf(own).length > 0 && !held ? () => setConfiguring(one.key) : undefined,
      // A widget every page holds is never removed, nor one a scope above locks here.
      removable: !own?.required && !held,
      held,
      locked,
      onLock: lockable && !held ? () => lock(one.key) : undefined,
      // Its texts are edited on it: each change is a change of its settings, saved as any other.
      edit: held
        ? undefined
        : { settings, declared: settingsOf(own), nameOf: (key: string) => settingName(t, `${widget}.${key}`, key), set: (key: string, value: unknown) => changeOne(one.key, (x) => ({ ...x, placement: { ...x.placement, settings: { ...x.placement.settings, [key]: value } } })) },
    };
  };
  const view = <GridView columns={grid.columns} row={grid.row} items={items.map(shown)} />;

  return (
    <>
      {editing ? (
        <Stack direction="row" role="toolbar" aria-label={t("dashboard.tools")} sx={{ alignItems: "center", flexWrap: "wrap", columnGap: 1, rowGap: 0.5, mb: 3 }}>
          <Typography variant="body2" color="text.secondary" sx={{ marginInlineEnd: "auto", inlineSize: { xs: "100%", sm: "auto" } }}>
            {t("dashboard.tools")}
          </Typography>
          <Button variant="text" size="small" icon="add" onClick={() => setAdding(true)} disabled={offered.length === 0}>
            {t("dashboard.add")}
          </Button>
          {resettable ? (
            <Button variant="text" size="small" icon="restart_alt" onClick={() => setResetting(true)} disabled={busy}>
              {t("dashboard.reset")}
            </Button>
          ) : null}
        </Stack>
      ) : null}
      {!editing ? (
        view
      ) : wide ? (
        <Suspense fallback={view}>
          <GridEditor columns={grid.columns} row={grid.row} items={items.map(framed)} onChange={arrange} onRemove={remove} onPin={pin} />
        </Suspense>
      ) : (
        <Suspense fallback={view}>
          <Typography variant="body2" color="text.secondary" sx={{ mb: 2 }}>
            {t("grid.narrow")}
          </Typography>
          <GridView
            columns={grid.columns}
            row={grid.row}
            items={items.map((one) => {
              const f = framed(one);
              return {
                ...shown(one),
                node: (
                  <WidgetFrame
                    live={f.live}
                    name={f.name}
                    icon={f.icon}
                    onSettings={f.onSettings}
                    onRemove={f.removable ? () => remove(one.key) : undefined}
                    style={{ cursor: "default", blockSize: "auto" }}
                  >
                    {f.node}
                  </WidgetFrame>
                ),
              };
            })}
          />
        </Suspense>
      )}

      <AddWidget
        open={adding}
        widgets={offered}
        onClose={() => setAdding(false)}
        onChoose={(widget) => {
          setAdding(false);
          if (settingsOf(widget).length > 0) setPreparing(widget);
          else insert(widget, {});
        }}
      />

      <Suspense>
        {preparing ? (
          <WidgetSettings
            widget={preparing.code}
            title={t("dashboard.add.widget", { widget: name(preparing.code) })}
            icon={iconOf(preparing.code)}
            applyLabel={t("dashboard.insert")}
            declared={settingsOf(preparing)}
            values={Object.fromEntries(settingsOf(preparing).map((s) => [s.key, s.default]))}
            onClose={() => setPreparing(null)}
            onApply={(settings) => {
              insert(preparing, settings);
              setPreparing(null);
            }}
          />
        ) : null}
        {configured ? (
          <WidgetSettings
            widget={configured.placement.widget}
            title={t("dashboard.settings.title", { widget: name(configured.placement.widget) })}
            icon={iconOf(configured.placement.widget)}
            declared={settingsOf(declared(configured.placement.widget))}
            values={configured.placement.settings}
            onClose={() => setConfiguring(null)}
            onApply={(settings) => {
              changeOne(configured.key, (one) => ({ ...one, placement: { ...one.placement, settings }, node: null }));
              setConfiguring(null);
            }}
          />
        ) : null}
      </Suspense>

      <ConfirmDialog open={resetting} title={t("dashboard.reset.title")} confirmLabel={t("dashboard.reset")} cancelLabel={t("dashboard.cancel")} busy={busy} onConfirm={() => void reset()} onClose={() => setResetting(false)}>
        {t("dashboard.reset.body")}
      </ConfirmDialog>
      {guard}
    </>
  );
}
