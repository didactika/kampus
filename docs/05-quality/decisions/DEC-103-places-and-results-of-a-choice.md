---
id: DEC-103
status: accepted
---

# DEC-103 The places of a choice are counted under a lock, and few answers are not shown

- Date: 2026-12-24
- Context: A choice is used to give places: groups for a workshop, days to present. The whole course answers it in the minute it opens. Its results are also shown to those who answer, and a small group is easy to read.
- Options considered:
  - Keep the options only in the settings and count the answers without a lock. One place would be given twice when two people ask for it at once.
  - Keep in each option how many are taken. One more number that may be wrong, and it has to be corrected each time an answer goes away with an account or a course.
  - A row for each option, that whoever answers locks while they count (chosen). Only those who want the same option with places wait for each other.
- Decision:
  - **Options.** They are settings, written in the editor of the course and copied with it, and `activity_choice.option` follows them. An option that somebody chose is not deleted: the teacher takes away its answers first, knowing it. With fewer places than answers, nobody loses theirs.
  - **Results.** One setting says when learners see them, and another whether with names. Without names they are not told until three people have answered. It is the number the other types with answers of people start from.
  - **Names.** Who answers is told before it who will see their name, and it is kept: a teacher cannot begin to show the names once somebody has answered. Hiding them is always possible. The other way, telling people afterwards, would come too late for whoever would have answered otherwise.
  - **Before it opens** the options are always read. There is no setting for it: whoever may open the activity may prepare the answer, and a question that must not be known yet is hidden, or has a condition.
  - **Answers of others.** A teacher chooses for people at any time, since what is wrong is often found once it has closed. The person reads that it was done for them.
  - **Who leaves the course** keeps the place. Enrolments end and come back, and giving the place away by oneself could not be undone; the list tells who is no longer in the course, and their answers are taken away with the others.
- Consequences: Choosing among the same few places is one after another, some milliseconds each. The number of answers is not told to learners while there are fewer than three.
- Affected artifacts: `crates/activity/plugins/choice`, [choice](../../00-domain-model/choice.md), [data model](../../03-design/data-model/choice.md).
