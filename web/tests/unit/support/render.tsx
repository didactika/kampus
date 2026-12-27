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

/** Draws what a test needs, as React does in the browser, and takes it away when the test ends. */

import { act, type ReactNode } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach } from "vitest";

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

/** What the test that runs has drawn. */
const drawn: Root[] = [];

afterEach(async () => {
  await act(async () => {
    for (const root of drawn.splice(0)) root.unmount();
  });
  document.body.replaceChildren();
});

/** Where to draw in a place. It is taken away when the test ends, so nothing of it is left waiting once the page is gone. */
export function rootIn(place: Element): Root {
  const root = createRoot(place);
  drawn.push(root);
  return root;
}

/** A hook that is running: what it gives now, and how to give it other values or take it away. */
export interface Running<P, R> {
  readonly now: () => R;
  readonly give: (props: P) => Promise<void>;
  readonly leave: () => Promise<void>;
}

/** `await running((n) => useSettled(n), 1)`: a hook running with some values, inside what `around` gives. */
export async function running<P, R>(hook: (props: P) => R, first: P, around: (inside: ReactNode) => ReactNode = (inside) => inside): Promise<Running<P, R>> {
  let last: R;
  function Page({ props }: { readonly props: P }) {
    last = hook(props);
    return null;
  }
  const root = rootIn(document.createElement("div"));
  const give = (props: P) => act(async () => root.render(around(<Page props={props} />)));
  await give(first);
  return { now: () => last, give, leave: () => act(async () => root.unmount()) };
}
