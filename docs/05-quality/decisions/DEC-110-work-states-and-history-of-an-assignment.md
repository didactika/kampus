---
id: DEC-110
status: accepted
---

# DEC-110 The work of an assignment has three states and a history, and its grade is written with the gradebook

- Date: 2026-12-24
- Context: Work goes back and forth between its author and whoever teaches, and a grade that changed is asked about months later. The gradebook has the grade that counts, and the assignment has the work it was given for.
- Options considered:
  - A state for every step, *graded* and *late* among them. Two things that change apart, the work and its grade, would be kept in one word, and it would have to be corrected each time a date changes.
  - The grade only in the gradebook, which has no place for files nor formatted text, and no version to compare.
  - Three states of the work, with the grade beside it and a history (chosen).
- Decision:
  - **States.** `draft`, `submitted` and `returned`. Whether the work waits for a grade is told by comparing when it was graded and when it was handed in, and whether it is late by comparing with the dates its author has now.
  - **One operation** saves and hands in, so that what the work needs is checked in one place. It names the version it was changed from, and the same work sent again answers as the first time, since a phone sends twice when the answer is lost.
  - **A draft is not shown** to whoever teaches while its author may change it: they read that it is there. A setting that shows it would make people write elsewhere until the last day.
  - **Work given back** is open to its author past the last moment, because whoever gives it back wants it again. A last moment set later than that is honoured.
  - **The history** keeps who handed in, took back, gave back and graded, and the grade before and after each change.
  - **The gradebook** has the grade in the same transaction. The author reads the grade that counts there, and only when it is shown there, so hiding a grade hides also what was said of it.
  - **An owner that is a person or a group**, and the number of the attempt, are in the table from the first version, although only one attempt of a person is used now. Adding them later would change every row of every campus.
  - **Work is part of the academic record**, as its grade: it stays when an account is erased and goes when its retention ends.
- Consequences: Whoever teaches cannot help with a draft before it is handed in; the author hands it in and gets it back. A highest grade lower than one already given is refused, so it is changed after correcting those grades. A scale cannot be the highest grade yet: what a type tells of its grades is a number.
- Affected artifacts: `crates/activity/plugins/assignment`, [assignment](../../00-domain-model/assignment.md), [data model](../../03-design/data-model/assignment.md).
