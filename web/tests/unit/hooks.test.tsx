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

/** The hooks every screen shares: changes, readings, drafts, saving as it changes and asking again. */

import { act } from "react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import { ToastProvider } from "@kampus/ui";

import { ApiError } from "../../src/api/problem";
import { useAutosave } from "../../src/features/layouts/useAutosave";
import { useAction } from "../../src/features/shell/useAction";
import { useDraft } from "../../src/features/shell/useDraft";
import { usePolling, waitAfter } from "../../src/features/shell/usePolling";
import { useRead, type Read } from "../../src/features/shell/useRead";
import { running } from "./support/render";

const router = vi.hoisted(() => ({ refresh: vi.fn() }));

vi.mock("next/navigation", () => ({ useRouter: () => router }));
vi.mock("../../src/i18n/I18nProvider", () => ({ useI18n: () => ({ t: (key: string) => key }) }));

/** A promise and how to end it. */
function pending<T>() {
  let end!: (value: T) => void;
  let fail!: (failure: unknown) => void;
  const promise = new Promise<T>((resolve, reject) => {
    end = resolve;
    fail = reject;
  });
  return { promise, end, fail };
}

beforeEach(() => {
  router.refresh.mockClear();
  document.body.replaceChildren();
});
afterEach(() => vi.useRealTimers());

describe("a change", () => {
  const start = () => running(() => useAction({ refresh: true }), null, (inside) => <ToastProvider closeLabel="Close">{inside}</ToastProvider>);

  it("is busy until it ends, and the page is read again only when it was done", async () => {
    const hook = await start();
    const change = pending<void>();
    let done: Promise<boolean>;
    await act(async () => {
      done = hook.now().run(() => change.promise);
    });
    expect(hook.now().busy).toBe(true);
    await act(async () => change.end());
    expect(await done!).toBe(true);
    expect(hook.now().busy).toBe(false);
    expect(router.refresh).toHaveBeenCalledOnce();
  });

  it("tells that the page is being read again until it has been read", async () => {
    const hook = await start();
    const reading = pending<void>();
    router.refresh.mockReturnValueOnce(reading.promise);
    await act(async () => {
      await hook.now().run(() => Promise.resolve());
    });
    expect(hook.now()).toMatchObject({ busy: false, refreshing: true });
    await act(async () => reading.end());
    expect(hook.now()).toMatchObject({ busy: false, refreshing: false });
  });

  it("gives what is wrong with each field until the person changes it", async () => {
    const hook = await start();
    const refused = new ApiError(422, "x", {}, [
      { field: "name", rule: "required" },
      { field: "code", rule: "code" },
    ]);
    await act(async () => {
      expect(await hook.now().run(() => Promise.reject(refused))).toBe(false);
    });
    expect(router.refresh).not.toHaveBeenCalled();
    expect(Object.keys(hook.now().problems)).toEqual(["name", "code"]);
    await act(async () => hook.now().forget("name"));
    expect(Object.keys(hook.now().problems)).toEqual(["code"]);
  });
});

describe("a reading", () => {
  it("never shows the answer to an earlier question, even when it arrives last", async () => {
    const answers = new Map<string, ReturnType<typeof pending<string>>>([["/a", pending<string>()], ["/b", pending<string>()]]);
    const hook = await running<string, Read<string>>((address) => useRead(address, (asked) => answers.get(asked)!.promise), "/a");
    expect(hook.now()).toMatchObject({ data: undefined, reading: true });
    await hook.give("/b");
    await act(async () => answers.get("/b")!.end("b"));
    await act(async () => answers.get("/a")!.end("a"));
    expect(hook.now()).toMatchObject({ data: "b", reading: false });
  });

  it("tells its failure and can be asked again", async () => {
    const load = vi.fn().mockRejectedValueOnce(new ApiError(503, "x")).mockResolvedValueOnce("b");
    const hook = await running(() => useRead<string>("/a", load), null);
    expect(hook.now().failure).toBeInstanceOf(ApiError);
    await act(async () => hook.now().again());
    expect(hook.now()).toMatchObject({ data: "b", failure: undefined, reading: false });
  });
});

describe("a form over what the server keeps", () => {
  it("follows the server, field by field, without losing what the person is changing", async () => {
    const hook = await running((saved: { name: string; note: string }) => useDraft(saved), { name: "a", note: "x" });
    await act(async () => hook.now().change((draft) => ({ ...draft, name: "mine" })));
    await hook.give({ name: "b", note: "y" });
    expect(hook.now()).toMatchObject({ draft: { name: "mine", note: "y" }, dirty: true });
    await act(async () => hook.now().discard());
    expect(hook.now()).toMatchObject({ draft: { name: "b", note: "y" }, dirty: false });
  });

  it("has nothing to save once it is kept, whatever the server makes of it", async () => {
    const hook = await running((saved: { name: string }) => useDraft(saved), { name: "a" });
    await act(async () => hook.now().change({ name: " b " }));
    await act(async () => hook.now().settle({ name: " b " }));
    expect(hook.now().dirty).toBe(false);
    await hook.give({ name: "b" });
    expect(hook.now()).toMatchObject({ draft: { name: "b" }, dirty: false });
  });
});

describe("saving as it changes", () => {
  it("puts quick changes together and never has two saves on their way", async () => {
    vi.useFakeTimers();
    const saves = [pending<boolean>(), pending<boolean>()];
    const save = vi.fn(() => saves[save.mock.calls.length - 1]!.promise);
    const hook = await running(() => useAutosave(save, 400), null);
    await act(async () => {
      hook.now().touch();
      hook.now().touch();
      vi.advanceTimersByTime(400);
    });
    expect(save).toHaveBeenCalledTimes(1);
    await act(async () => {
      hook.now().touch();
      vi.advanceTimersByTime(400);
    });
    expect(save).toHaveBeenCalledTimes(1);
    await act(async () => saves[0]!.end(true));
    expect(save).toHaveBeenCalledTimes(2);
    expect(hook.now().pending).toBe(true);
    await act(async () => saves[1]!.end(true));
    expect(hook.now().pending).toBe(false);
  });

  it("keeps pending what could not be saved, and saves it when asked", async () => {
    vi.useFakeTimers();
    const save = vi.fn().mockResolvedValueOnce(false).mockResolvedValueOnce(true);
    const hook = await running(() => useAutosave(save, 400), null);
    await act(async () => {
      hook.now().touch();
      await vi.advanceTimersByTimeAsync(400);
    });
    expect(hook.now().pending).toBe(true);
    await act(async () => {
      expect(await hook.now().flush()).toBe(true);
    });
    expect(hook.now().pending).toBe(false);
  });
});

describe("asking again every so often", () => {
  it("waits longer after each failure, up to a limit", () => {
    expect([0, 1, 2, 10].map((failures) => waitAfter(10_000, failures))).toEqual([10_000, 20_000, 40_000, 160_000]);
  });

  it("never asks twice at the same time, and stops when the page is left", async () => {
    vi.useFakeTimers();
    const asked: ReturnType<typeof pending<void>>[] = [];
    const ask = vi.fn(() => {
      const one = pending<void>();
      asked.push(one);
      return one.promise;
    });
    const hook = await running(() => usePolling(ask, 1000), null);
    await act(async () => vi.advanceTimersByTimeAsync(5000));
    expect(ask).toHaveBeenCalledTimes(1);
    await act(async () => asked[0]!.end());
    await act(async () => vi.advanceTimersByTimeAsync(1200));
    expect(ask).toHaveBeenCalledTimes(2);
    await hook.leave();
    asked[1]!.end();
    await vi.advanceTimersByTimeAsync(5000);
    expect(ask).toHaveBeenCalledTimes(2);
  });

  it("rests while the page is out of sight", async () => {
    vi.useFakeTimers();
    const sight = vi.spyOn(document, "visibilityState", "get").mockReturnValue("hidden");
    const ask = vi.fn(async () => undefined);
    const hook = await running(() => usePolling(ask, 1000), null);
    await act(async () => vi.advanceTimersByTimeAsync(5000));
    expect(ask).not.toHaveBeenCalled();
    sight.mockReturnValue("visible");
    await act(async () => {
      document.dispatchEvent(new Event("visibilitychange"));
      await vi.advanceTimersByTimeAsync(10);
    });
    expect(ask).toHaveBeenCalledOnce();
    sight.mockRestore();
    await hook.leave();
  });
});
