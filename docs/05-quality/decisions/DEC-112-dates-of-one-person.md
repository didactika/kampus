---
id: DEC-112
status: accepted
---

# DEC-112 The dates of one person are an exception, given from their work

- Date: 2026-12-25
- Context: The most common thing whoever teaches is asked for is more time, and it is asked while the list of the work or the work of that person is open. The exceptions of every activity have a page of their own, away from there. Handing in must also be closed for one person before the others, and opened again.
- Options considered:
  - Dates and a lock kept in the assignment. The calendar, the conditions, the progress and the exceptions page would not know of them, and two places could say different things.
  - Only the exceptions page. It takes six steps, and whoever grades leaves the work they were reading.
  - The exception of every activity, written from the list and from the work (chosen).
- Decision:
  - **It is the exception of the course module** for that person: the same row, the same permission (`activities.exception.manage`) and the same event. The exceptions page shows it and changes it.
  - **Closing is a last moment that already passed**, so nothing new has to be asked when somebody hands in. Opening again takes it away.
  - **An exception may say until when work is accepted although the assignment does not**, as long as the type of activity has a last moment: without it, nobody could be closed in an assignment that accepts late work. Every other date is still only changed, never added.
  - **The dates carry a version**: who writes over dates somebody else has just changed is told.
  - **Why** is read by whoever may change the dates. The person reads their dates, and not why.
- Consequences: Somebody with an exception of their group and one of their own follows their own, as in every activity. Closing somebody takes away the last moment they had of their own, which is written again when they are opened until another date.
- Affected artifacts: `crates/activities` (exceptions), `crates/activity/plugins/assignment`, [activities](../../00-domain-model/activities.md), [assignment](../../00-domain-model/assignment.md).
