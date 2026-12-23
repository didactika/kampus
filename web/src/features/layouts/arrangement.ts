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

/**
 * The widgets of a page while a person arranges it, and how they follow what the server gives each time it renders the
 * page: every widget keeps its key, so what the person is doing in it is not lost, and what they arranged is never put
 * back by an answer that was already on its way.
 */

import type { ReactNode } from "react";

import type { AvailableWidget, Placement } from "../../api/types";
import { room, settle } from "./grid/engine";

/** A widget placed on the page, with what it shows when it was rendered by the server. */
export interface PlacedWidget {
  readonly placement: Placement;
  readonly node: ReactNode;
}

/** A widget while the page is arranged; one added or changed since has nothing to show until it is rendered again. */
export interface Arranged {
  readonly key: number;
  readonly placement: Placement;
  readonly node: ReactNode | null;
}

/** What tells whether a widget is as another answer has it: what is saved of it. */
const sameAs = (a: Placement, b: Placement) => savedText(a) === savedText(b);

/** What is saved of a widget. */
export function saved({ widget, x, y, w, h, pinned, locked, settings }: Placement) {
  return { widget, x, y, w, h, pinned, locked, settings };
}

/** What is saved of a widget, as text. */
const savedText = (placement: Placement) => JSON.stringify(saved(placement));

/**
 * `keyed(widgets, known, next)`: the widgets of an answer, each with the key it already had: the one of the widget as it
 * was, or of another of its kind; a new one takes the next key.
 */
export function keyed(widgets: readonly PlacedWidget[], known: readonly Arranged[], next: () => number): Arranged[] {
  const left = [...known];
  const take = (fits: (one: Arranged) => boolean) => {
    const at = left.findIndex(fits);
    return at < 0 ? undefined : left.splice(at, 1)[0]?.key;
  };
  const exact = widgets.map(({ placement }) => take((one) => sameAs(one.placement, placement)));
  return widgets.map(({ placement, node }, i) => ({ key: exact[i] ?? take((one) => one.placement.widget === placement.widget) ?? next(), placement, node }));
}

/** Whether an answer has the page as the person arranged it. */
export function agrees(items: readonly Arranged[], widgets: readonly PlacedWidget[]): boolean {
  const own = items.map((one) => savedText(one.placement)).sort();
  const theirs = widgets.map((one) => savedText(one.placement)).sort();
  return own.length === theirs.length && own.every((text, i) => text === theirs[i]);
}

/** The widgets as the person arranged them, those with nothing to show taking what an answer shows of them. */
export function filled(items: readonly Arranged[], answer: readonly Arranged[]): Arranged[] {
  return items.map((one) => (one.node === null ? { ...one, node: answer.find((a) => sameAs(a.placement, one.placement))?.node ?? null } : one));
}

/** The widgets of a page with every one not pinned risen to the ones above it, as the server keeps them. */
export function fall(items: readonly Arranged[]): Arranged[] {
  const settled = settle(items.map(({ key, placement: { x, y, w, h, pinned } }) => ({ key, x, y, w, h, pinned })));
  return items.map((one, i) => ({ ...one, placement: { ...one.placement, y: settled[i]!.y } }));
}

/** The widgets with one more, at its default size, in the first room that holds it. */
export function withWidget(items: readonly Arranged[], key: number, widget: AvailableWidget, settings: Record<string, unknown>, columns: number): Arranged[] {
  const size = { w: Math.min(widget.sizes.default.w, columns), h: widget.sizes.default.h };
  const at = room(items.map((one) => ({ key: one.key, ...one.placement })), size, columns);
  const placement: Placement = { widget: widget.code, ...at, ...size, pinned: false, locked: false, held: false, grows: widget.sizes.grows ?? false, settings, permission: null };
  return fall([...items, { key, placement, node: null }]);
}
