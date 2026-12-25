import { describe, expect, it } from "vitest";

import { discussionHref, discussionsAddress, type Message, type Messages, partAddress, searches, shownOf, withAnswer, withChanged, withEarlier, withLater } from "../../../crates/activity/plugins/forum/web/src/forum";

/** A message by its id, under another or not. */
const message = (id: string, under: string | null = null) => ({ id, under, body: id, unread: true }) as unknown as Message;

/** What shows of a discussion of some messages. */
const part = (items: readonly Message[], more: Partial<Messages> = {}): Messages => ({ discussion: { id: "d", title: "The exam", answers: items.length }, first: message("first"), items: [...items], before: 0, previous: null, next: null, ...more }) as unknown as Messages;

const ids = (messages: Messages | null) => messages?.items.map(({ id }) => id);

describe("the addresses of a forum", () => {
  it("say only what is asked", () => {
    expect(discussionsAddress("m", { show: "all", group: "" })(20)).toBe("/activity_forum/forums/m/discussions?limit=20");
    expect(discussionsAddress("m", { show: "unread", group: "g" })(20)).toBe("/activity_forum/forums/m/discussions?unread=true&group=g&limit=20");
    expect(partAddress("d", { message: "x" })).toBe("/activity_forum/discussions/d/messages?message=x&limit=20");
    expect([discussionHref("/f", "d"), discussionHref("/f", "d", "x")]).toEqual(["/f?discussion=d", "/f?discussion=d&message=x"]);
  });

  it("search once a word has two letters", () => {
    expect(["", "a", "a b", "an exam", " ¿é "].map(searches)).toEqual([false, false, false, true, true]);
  });
});

describe("what shows of a discussion", () => {
  const [one, under, two] = [message("one"), message("under", "one"), message("two")];

  it("grows with the parts before and after it", () => {
    const now = part([two], { previous: "p", next: "n", before: 5 });
    const later = withLater(now, part([message("three")], { before: 6, previous: "two" }));
    expect([ids(later), later.previous, later.next, later.before]).toEqual([["two", "three"], "p", null, 5]);
    const earlier = withEarlier(now, part([one, under], { before: 3, previous: "q", next: "under" }));
    expect([ids(earlier), earlier.previous, earlier.next, earlier.before]).toEqual([["one", "under", "two"], "q", "n", 3]);
  });

  it("has an answer in its place, and is read again when that place does not show", () => {
    const now = part([one, under, two]);
    expect(ids(withAnswer(now, message("new")))).toEqual(["one", "under", "two", "new"]);
    expect(ids(withAnswer(now, message("new", "one")))).toEqual(["one", "under", "new", "two"]);
    expect(withAnswer(now, message("new"))?.discussion.answers).toBe(4);
    expect(withAnswer(now, message("new", "elsewhere"))).toBeNull();
    const cut = part([one, under], { next: "n" });
    expect([withAnswer(cut, message("new")), withAnswer(cut, message("new", "one"))]).toEqual([null, null]);
  });

  it("changes a message where it is, and the title with the one that starts it", () => {
    const now = withChanged(part([one, two]), { ...two, body: "changed" });
    expect([now.items[1]?.body, now.discussion.title, now.first?.body]).toEqual(["changed", "The exam", "first"]);
    const started = withChanged(now, { ...message("first"), body: "again" }, "Another title");
    expect([started.first?.body, started.discussion.title]).toEqual(["again", "Another title"]);
  });
});

describe("what was shown", () => {
  const items = ["a", "b", "c", "d"].map((id) => message(id));

  it("is told in runs without a gap, from the start when it began there", () => {
    expect(shownOf(part(items), new Set(["a", "b"]))).toEqual([{ from: null, through: "b" }]);
    expect(shownOf(part(items), new Set(["a", "c", "d"]))).toEqual([
      { from: null, through: "a" },
      { from: "c", through: "d" },
    ]);
    expect(shownOf(part(items, { previous: "p" }), new Set(["a", "b"]))).toEqual([{ from: "a", through: "b" }]);
    expect(shownOf(part(items), new Set())).toEqual([]);
  });
});
