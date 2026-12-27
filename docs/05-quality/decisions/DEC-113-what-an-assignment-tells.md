---
id: DEC-113
status: accepted
---

# DEC-113 An assignment tells what a person has to do something about

- Date: 2026-12-25
- Context: Somebody who does not know that their work was given back, or that the due date is tomorrow, misses it. Somebody who is told of everything stops reading.
- Options considered:
  - Every change of the work is a notification for everybody around it. In a course of 200 people, whoever grades gets 200 for each assignment.
  - Only those that ask for something, each of a type that the campus and the person turn on and off by channel (chosen).
- Decision:
  - **To the author of the work**: it was given back (inbox and mail, because it is open again), something was said of it, their dates are others, and less than a day is left and they have not handed in.
  - **To whoever grades**: work arrived. No channel has it on until the campus or the person wants it.
  - **A new grade is told by the gradebook**, as for any activity, which knows when it may be read. What is said of the work later, with the same grade, is told by the assignment, and only to who may read it.
  - **Everything is read again when it is told**, so nobody hears of what was hidden, closed or taken away meanwhile. Nobody is told that handing in was closed for them: whoever closed it says why.
  - **What is due soon** is looked at every hour by the dates of each person, and told once for each date.
- Consequences: The events of the assignment name the person and the assignment, and never what was handed in, said or graded.
- Affected artifacts: `crates/activity/plugins/assignment` (events, listeners, job, types of notification), `crates/activities` (who may open an activity, which are due), [assignment](../../00-domain-model/assignment.md).
