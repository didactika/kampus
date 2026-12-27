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
// @package   web/tests
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

/** The pages of a forum in the browser: what counts as read, and what somebody is writing. */

import { act, type ReactNode } from "react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import { ToastProvider } from "@kampus/ui";

import type { ComposerProps } from "../../../crates/activity/plugins/forum/web/src/Composer";
import { Conversation } from "../../../crates/activity/plugins/forum/web/src/Conversation";
import type { Forum, Message, Messages, Place } from "../../../crates/activity/plugins/forum/web/src/forum";
import { useShown } from "../../../crates/activity/plugins/forum/web/src/useShown";
import { rootIn, running } from "./support/render";

const browserApi = vi.hoisted(() => vi.fn(async (..._: unknown[]) => undefined));
vi.mock("@kampus/web/host/client", () => ({
  browserApi,
  EmptyState: () => null,
  ItemMenu: () => null,
  useAction: () => ({ busy: false, problems: {}, forget: () => undefined, run: async (what: () => Promise<unknown>) => (await what(), true) }),
  useGo: () => () => undefined,
  useI18n: () => ({ t: (key: string, params?: { readonly name?: string }) => [key, params?.name].filter(Boolean).join(" "), number: String }),
  useViewing: () => false,
  versioned: () => ({}),
}));
vi.mock("../../../crates/activity/plugins/forum/web/src/MessageItem", () => ({
  MessageItem: ({ message, onAnswer, onEdit, children }: { message: Message; onAnswer?: () => void; onEdit: () => void; children?: ReactNode }) => (
    <article>
      {onAnswer ? <button onClick={onAnswer}>answer {message.id}</button> : null}
      <button onClick={onEdit}>edit {message.id}</button>
      {children}
    </article>
  ),
}));
vi.mock("../../../crates/activity/plugins/forum/web/src/lazy", () => ({
  Composer: ({ label, onCancel, onDirty }: ComposerProps) => (
    <form aria-label={label}>
      <button type="button" onClick={() => onDirty(true)}>write</button>
      <button type="button" onClick={onCancel}>cancel</button>
    </form>
  ),
  VersionsDialog: () => null,
}));

const message = (id: string, more: Partial<Message> = {}) => ({ id, under: null, body: id, files: [], unread: true, private: false, deleted: false, mine: false, author: { name: id }, ...more }) as unknown as Message;
const part = (...ids: readonly string[]) => ({ discussion: { id: "d", title: "The exam", answers: ids.length, may_answer: true, unread: 0 }, first: message("first"), items: ids.map((id) => message(id)), before: 0, previous: null, next: null }) as unknown as Messages;

describe("what has been on the screen", () => {
  let tell: IntersectionObserverCallback;
  const ends = new Map<string, HTMLElement>();
  /** What comes into sight (or leaves it) at an instant. */
  const moved = (time: number, inside: boolean, ...ids: readonly string[]) => {
    vi.setSystemTime(time);
    tell(ids.map((id) => ({ target: ends.get(id), isIntersecting: inside, time }) as unknown as IntersectionObserverEntry), {} as IntersectionObserver);
  };
  const told = () => browserApi.mock.calls.map(([, sent]) => (sent as { body: unknown }).body);

  beforeEach(async () => {
    vi.useFakeTimers();
    browserApi.mockClear();
    vi.stubGlobal(
      "IntersectionObserver",
      class {
        constructor(callback: IntersectionObserverCallback) {
          tell = callback;
        }
        observe = () => undefined;
        unobserve = () => undefined;
        disconnect = () => undefined;
      },
    );
  });
  afterEach(() => {
    vi.useRealTimers();
    vi.unstubAllGlobals();
  });
  const start = async () => {
    const hook = await running((now: Messages) => useShown(now, true), part("one", "two", "three", "four"));
    for (const id of ["one", "two", "three", "four"]) {
      const end = document.createElement("div");
      end.dataset["message"] = id;
      ends.set(id, end);
      hook.now()(end);
    }
    return hook;
  };

  it("is read once it stays there for a moment, and told together", async () => {
    await start();
    moved(0, true, "one", "two");
    vi.advanceTimersByTime(900);
    expect(told()).toEqual([]);
    vi.advanceTimersByTime(200);
    expect(told()).toEqual([{ from: null, through: "two" }]);
  });

  it("is not read when it only passes by", async () => {
    await start();
    moved(0, true, "one", "two", "three");
    moved(300, false, "one", "two", "three");
    moved(300, true, "four");
    vi.advanceTimersByTime(1100);
    expect(told()).toEqual([{ from: "four", through: "four" }]);
  });

  it("is read when it stayed long enough before leaving, though the page never stops", async () => {
    const hook = await start();
    moved(0, true, "one");
    moved(800, true, "two");
    moved(1400, false, "one");
    await hook.leave();
    expect(told()).toEqual([{ from: null, through: "one" }]);
  });
});

describe("what somebody is writing", () => {
  const show = async () => {
    const forum = { kind: "discussions", main: [], rights: {}, edit_minutes: 30, max_files: 0, max_file_mb: 1 } as unknown as Forum;
    const place = { module: "m", scope: "s", href: "/f" } as unknown as Place;
    await act(async () =>
      rootIn(document.body.appendChild(document.createElement("div"))).render(
        <ToastProvider closeLabel="Close">
          <Conversation place={place} forum={forum} read={part("one", "two")} sent={null} />
        </ToastProvider>,
      ),
    );
  };
  const press = (name: string) => act(async () => [...document.querySelectorAll("button")].filter((one) => one.textContent === name).at(-1)!.click());
  const written = () => [...document.querySelectorAll("form")].map((form) => form.getAttribute("aria-label"));
  const asks = () => document.body.textContent?.includes("activity_forum.discard.title");

  it("is thrown away only by saying so, when another message is answered or changed or it is cancelled", async () => {
    await show();
    await press("answer one");
    await press("write");
    for (const other of ["answer two", "edit two", "cancel"]) {
      await press(other);
      expect([asks(), written()], other).toEqual([true, ["activity_forum.answer.to one"]]);
      await press("activity_forum.discard.stay");
    }
    await press("answer two");
    await press("activity_forum.discard");
    expect(written()).toEqual(["activity_forum.answer.to two"]);
  });

  it("gives way without asking while it says nothing", async () => {
    await show();
    await press("answer one");
    await press("answer two");
    expect([asks(), written()]).toEqual([false, ["activity_forum.answer.to two"]]);
    await press("cancel");
    expect(written()).toEqual([]);
  });
});
