---
id: DEC-107
status: accepted
---

# DEC-107 A deleted message with answers leaves its place, and an answer to one person is told to nobody else

- Date: 2026-12-25
- Context: People regret what they wrote, teachers delete what should not be there, and accounts are erased. In the middle of a discussion there are answers of others that are not to be lost, nor to seem an answer to something else. A teacher also has to say something to one person without leaving the discussion.
- Decision:
  - **A person deletes what they wrote while nobody answered it**, in the same minutes in which they may change it: thirty at first. It is a setting that comes down from the campus and its categories to the course, and not one of each forum, since people expect the same in all of them. After that it is part of what others said, and they ask the teacher.
  - **A changed message says so**, with when and, when it was not its author, who. What it was before is kept, with the names of its files, and read by whoever keeps order: to accuse somebody of what they wrote needs no picture of the screen. The files themselves are not kept.
  - **Who keeps order deletes anything.** A message with answers leaves its place, without its text, what it was before, its files or its words in the search; once its last answer goes, the place goes too. With the message that starts a discussion goes the whole of it.
  - **An erased account** leaves the same places, and nothing that says whose they were. The title of a discussion was theirs, so it goes; the discussion stays when others wrote in it.
  - **Who did it is in the log of the platform**, as an event that tells the message and never its text.
  - **An answer to one person** is a mark of the message. It does not count for the others, does not move the discussion up and leaves no trace for those who do not read it, not even the empty place of what it answers, so nobody asks what it said. It has no answers: for a conversation of two there are messages.
  - **Nothing is written twice.** The page gives each message a key before it sends it, and the same key again finds what was written.
- Consequences: Whoever reads a discussion sees that something was deleted, not what nor why. What was written and changed is kept as long as its message, and goes with the account of whoever wrote it.
- Affected artifacts: `crates/activity/plugins/forum`, [forum](../../00-domain-model/forum.md).
