---
id: DEC-105
status: accepted
---

# DEC-105 A forum is of one of four kinds, and a discussion is of a group or of everybody

- Date: 2026-12-25
- Context: The same tool is used to ask doubts, to announce, to talk about one thing and to have each person think before they read the others. Many platforms make of it several types, or a page of settings that few understand. Groups complicate it more: who reads what depends on how they work and on whom the discussion is for.
- Options considered:
  - One type for each use. The teacher chooses before knowing, and to change means to start again.
  - Separate settings for who starts, who answers and who sees what. Most combinations make no sense.
  - One setting with four kinds named by what they are for, and permissions for who may do more (chosen).
- Decision:
  - **Four kinds**: discussions, announcements, one discussion, and questions. The kind says who starts and who answers; the permissions say who leads. Between the first, the second and the last it may change at any time, as what was written stays where it was. It does not turn into one discussion, or back, once something was written.
  - **The one discussion has no first message.** What it is about is what the instructions of the activity say, so there is one text to write and to correct, and not two that end up being different. Where groups count there is one for each group, made the first time somebody opens it.
  - **Questions**: nobody reads the answers of the others until they give theirs, and then at once, without waiting for the minutes in which it may be changed. Until then nothing tells that there are any answers: neither a count, nor who wrote last, nor the place of the question in the list, nor a notification, a search, a file or a report. A person who answers nothing to read the others is seen by the teacher, who reads all. When nobody may answer any more, everybody reads.
  - **Groups**: a discussion is of a group or of everybody, and it does not change. Where groups work apart, a learner reads those of everybody and does not write in them, since the other groups would read it. To write to several groups makes a discussion in each.
  - **Announcements are a kind of forum**, and not something else, so they are read, searched and followed as the rest.
- Consequences: A forum in which only some start discussions is made with the permissions of the activity, not with one more kind. A discussion for two groups together does not exist: it is for everybody or there are two.
- Affected artifacts: `crates/activity/plugins/forum`, [forum](../../00-domain-model/forum.md).
