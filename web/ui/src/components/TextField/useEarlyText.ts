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
// @package   web/ui
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later

"use client";

/**
 * What a person writes in a field before the page is alive. The server sends the field ready to write in, and on a slow
 * connection somebody starts before the client takes over: the text stays in sight, but nothing knows of it, and the
 * next render takes it away. The field tells it as soon as the client takes over, as if it had just been written.
 */

import { useEffect, useRef, useSyncExternalStore, type ChangeEvent, type RefObject } from "react";

/** A field that is written in. */
export type Written = HTMLInputElement | HTMLTextAreaElement;

const never = () => () => undefined;

/** The same text, whichever way its lines end. */
const lines = (text: string) => text.replace(/\r\n?/g, "\n");

/** `useEarlyText(field, value, onChange)`, with `field` the ref of the input and `value` what the page believes it holds. */
export function useEarlyText(field: RefObject<Written | null>, value: unknown, onChange: ((event: ChangeEvent<Written>) => void) | undefined): void {
  const served = useRef(useSyncExternalStore(never, () => false, () => true));
  const latest = useRef({ value, onChange });
  useEffect(() => {
    latest.current = { value, onChange };
  });
  useEffect(() => {
    const node = field.current;
    const { value: known, onChange: tell } = latest.current;
    if (!served.current || !node || typeof known !== "string" || !tell) return;
    served.current = false;
    if (node.value && lines(node.value) !== lines(known)) tell({ target: node, currentTarget: node } as ChangeEvent<Written>);
  }, [field]);
}
