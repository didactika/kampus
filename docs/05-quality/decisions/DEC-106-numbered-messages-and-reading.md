---
id: DEC-106
status: accepted
---

# DEC-106 Messages have a number in their discussion, and what a person has read is one number

- Date: 2026-12-25
- Context: The forum of a course may have twenty thousand people and two hundred thousand messages. Each person has to find what is new for them at once, in the list and in a discussion of five hundred answers. A row for each message read would be four thousand million.
- Options considered:
  - A row for each person and message, deleted after some weeks. It is large anyway, and what is old turns from unread to read without anybody having read it.
  - Compare the date of each message with the last visit. Whoever opened the first page of a long discussion would have read all of it.
  - Number the messages of a discussion and keep up to which one each person has read (chosen).
- Decision:
  - **The number is given while the discussion is held**, so it follows the order in which messages are kept, and nobody reads past one that comes later.
  - **The number stays inside.** One that is missing would tell a person of an answer to somebody else, or of a deleted message. What is shown, such as "7 of 9", is counted among what that person reads, and a page is asked for by a message and not by a number.
  - **What was read moves on with what was shown.** The page tells which messages it showed, and the number stops before the first that was not among them. So whoever reads the end first does not lose the beginning. It never goes back.
  - **The order of reading is another**: each answer to the discussion is followed by all that hangs from it, the oldest first. A message carries the number of the answer it hangs from, so a page comes from an index whatever the depth. To the eye there are two levels: a deeper answer says whom it answers. Endless steps to the right are not read on a phone.
  - **A discussion opens where the person left it**: at the first message they have not read.
  - **Unread messages are counted up to one hundred.** Nobody decides anything with a larger number, and to count them all would read the whole forum.
  - **What is told of a discussion in the list is kept with it**: how many messages everybody reads, how many are for one person, and which is the last of the first ones.
  - **The search reads the messages of its forum**, with their words without accents or capitals. It is measured, and a separate index waits until it is needed.
- Consequences: Somebody who opens a discussion at its end and never goes back keeps seeing it as unread, until they mark it as read. Messages of a discussion wait for each other while they are written, which is some milliseconds.
- Affected artifacts: `crates/activity/plugins/forum`, [forum](../../00-domain-model/forum.md), [data model](../../03-design/data-model/forum.md).
