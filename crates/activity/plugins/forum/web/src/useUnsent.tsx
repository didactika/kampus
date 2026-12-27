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
// @package   kampus-activity-forum
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

"use client";

/** Keeps a person from losing what they are writing when they cancel it or go on to write something else. */

import { type ReactNode, useCallback, useRef, useState } from "react";

import { ConfirmDialog } from "@kampus/ui";
import { useI18n } from "@kampus/web/host/client";

/** What `useUnsent` gives. */
export interface Unsent {
  /** Told by the composer whether it holds something not sent. */
  readonly onDirty: (dirty: boolean) => void;
  /** Goes on at once when nothing would be lost; asks first when something would. */
  readonly leave: (then: () => void) => void;
  /** The dialog that asks, inside the page. */
  readonly asking: ReactNode;
}

/** `const { onDirty, leave, asking } = useUnsent();` */
export function useUnsent(): Unsent {
  const { t } = useI18n();
  const dirty = useRef(false);
  const [waiting, setWaiting] = useState<{ readonly then: () => void } | null>(null);
  const onDirty = useCallback((now: boolean) => {
    dirty.current = now;
  }, []);
  const leave = useCallback((then: () => void) => (dirty.current ? setWaiting({ then }) : then()), []);
  return {
    onDirty,
    leave,
    asking: (
      <ConfirmDialog
        open={waiting !== null}
        tone="danger"
        title={t("activity_forum.discard.title")}
        confirmLabel={t("activity_forum.discard")}
        cancelLabel={t("activity_forum.discard.stay")}
        onClose={() => setWaiting(null)}
        onConfirm={() => {
          setWaiting(null);
          waiting?.then();
        }}
      >
        {t("activity_forum.discard.lead")}
      </ConfirmDialog>
    ),
  };
}
