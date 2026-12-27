---
id: DEC-141
status: accepted
---

# DEC-141 Versions of a question, and banks of courses and categories

- Date: 2026-12-25
- Context: A question is asked in several quizzes, over years, and gets corrected in between. Whoever answered it must still be graded and shown what they were asked. And the same questions serve several courses of a department.
- Options considered:
  - Changing a question where it is. What people answered yesterday would be shown today beside another text.
  - A copy of the question for each quiz. Correcting it means finding every copy, and what the copies tell about the question cannot be put together.
  - Versions: one that is ready never changes, and changing it makes another (chosen).
  - One bank for the whole campus, with permissions in each folder. Its folders would need a tree of permissions of their own, beside that of the campus.
  - A bank in each course and in each category (chosen).
- Decision:
  - A question has versions. One is a draft, written over as often as needed, or ready, and then it is never written again.
  - An activity asks the last version that is ready, unless whoever prepares it fixes one; an attempt keeps the one it began with.
  - Banks are of the scopes there are. Who reads one follows from the permissions of the course or the category; whoever prepares a course also reads the banks of the categories it is in, and writes in them only with the permission there.
  - The question holds what a list shows of its last version, written in the same transaction, so a list reads one table.
- Consequences: A bank keeps every version while the question is there. Moving a course to another category changes which banks its teachers read, as it does with everything else that comes from a category.
- Affected artifacts: `kampus-questions`, [question bank](../../00-domain-model/questions.md).
