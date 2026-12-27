---
id: DOM-ASSIGNMENT
status: accepted
origin: requirements
sourceOfTruth: model
---

# Assignment

Work that each person of a course hands in, as files, as a text written in Kampus or as both, for whoever teaches to read, grade and give back. It is a type of activity in a plugin of this repository (`activity_assignment`), so everything of [activities](./activities.md) holds for it: place, visibility, conditions, permissions, exceptions, groups, copy, bin, export and progress. This document has only what is its own. Requirement RF-052; decisions DEC-110 to DEC-113.

![Assignment domain model](./assignment.svg)

## Entities

| Entity | Level | Definition | Key attributes |
| --- | --- | --- | --- |
| Assignment | 1 | What is asked for and how it is graded | instructions, dates, what is handed in and its limits, drafts, declaration, highest grade, grade that passes |
| Work | 1 | What a person has in the assignment | author, attempt, state, text, when it was handed in, when it was given back, version |
| File of the work | 2 | A file handed in | order |
| Grade | 2 | What whoever teaches says of the work | grade, what is said, files given back, who, when, version |
| Event of the history | 3 | Something that happened to the work | what, who, when, the grade before and after, note |

The author of a piece of work is a person or a group, never both; in this version it is always a person, and each has one attempt.

## Business rules

| ID | Rule |
| --- | --- |
| RN-280 | An assignment asks for files, a text or both, and says how many files, how large and of which kinds, and how many words at most. Settings that do not go together are refused: dates out of order, a kind of file that is none, a grade that passes above the highest. The highest grade is never lowered under one that was given. What most assignments leave as it comes (the size and the kinds of the files, the words, drafts, the declaration and the grade to pass) waits under *More options*. |
| RN-281 | Whoever has `activity_assignment.submit` hands in between the dates that apply to them. Work handed in past the due date is late and says so; past the last moment, nothing is handed in. Whether work is late follows the dates its author has now, so more time given afterwards counts. |
| RN-282 | With drafts, what is saved waits until its author hands it in, and then it no longer changes. Without them, all that is saved is handed in, and it changes until the assignment ends or the work is graded. |
| RN-283 | The author takes back what they handed in while the assignment is open and nobody graded it: it is a draft again until they hand it in. |
| RN-284 | What the assignment does not ask for is refused whenever it is saved: a text, more files, a larger one or one of another kind, or the same file twice. When it is handed in every file is looked at; in a draft, only those just sent, so one kept before the assignment asked for less is still saved, and its author corrects it to hand it in. What the work lacks is checked when it is handed in: that it is not empty, its words, and that its author declared it is their own when that is asked. They accept the text of the assignment, or that of the campus. |
| RN-285 | A draft is only its author's: whoever looks at the work of others reads that there is one, and not what it says, until its author can no longer change it. |
| RN-286 | The work of a person is read by them and by whoever has `activity_assignment.submissions.view`, of the people whose work they may look at, one after another in the order and with the filters of the list. A file of it is read by the same people and by nobody else, whatever they know of its address. |
| RN-287 | Whoever has `activity_assignment.grade` gives a grade between 0 and the highest, with two decimals at most, what they say of it, and files. The gradebook has it in the same change, or neither does. Who handed nothing in may be graded too, and nobody grades nor gives back their own work, whatever their roles. An assignment without a highest grade has only words and files. |
| RN-288 | The author reads the grade that counts in the gradebook, whoever put it there, and only when the gradebook shows it to them: with a hidden grade, what was said of it is not told either. Words given without a grade are read in the same way. |
| RN-289 | Who changes some work, or a grade, says which version they changed; who grades or gives back also says which version of the work they read, which is none while it is a draft they are not shown. When it is no longer the last one, nothing changes and they are told. The same work sent again is not a change. |
| RN-290 | Each time the work is handed in, taken back, given back or graded is remembered, with who did it, when, and the grade there was before and after. |
| RN-291 | Whoever grades gives back handed-in work, with a note. Its author goes on with it although the last moment had passed, until a later one if it is set, and hands it in again. The grade it had stays until it is graded again. |
| RN-292 | To hand in counts for the progress of the activity; to take the work back, or to have it given back, undoes it. |
| RN-293 | The people of an assignment are listed by name or by when they handed in, the first first, and found by where their work stands, late among it. Going from one to the next follows the same order. |
| RN-294 | Several people are graded at once, 100 at most in one request, each with a grade by itself: what was said of their work stays. RN-287 and RN-289 hold for each, one that cannot be kept stops no other and tells why, and one that is already there changes nothing, so the same ones may be sent again. |
| RN-295 | The grades of a list go out in a sheet and come back. A sheet that comes back is read by its columns *id* and *grade*, wherever they are; it first tells which grades it would change and which lines are wrong, and changes nothing until those grades are given as in RN-294. A line without a grade, or with the one there is, changes nothing. |
| RN-296 | The work of a list is taken in one file, a folder for each person with their files and their text. What its author may still change is not in it (RN-285). |
| RN-297 | Whoever has `activities.exception.manage` gives a person other dates from the list or from their work, or closes handing in for them and opens it again. It is their exception in the course module (RN-084 to RN-086), and changes nothing for the rest. It may say until when work is accepted although the assignment does not. Why is read only by whoever may change the dates. |
| RN-298 | The author of some work is told that it was given back, that something new was said of it when they may read it (RN-288), and that their dates are others; and less than a day before their due date, once, that they have not handed in. Whoever grades somebody is told that their work arrived when they ask for it. Nobody is told of an assignment they may not open. |

## Main flows

- **Hand in an assignment** (UC-080): write, add files, hand in, and read the grade when it is there.
- **Grade an assignment** (UC-081): find who waits, read, grade, and give back what is not finished; or grade many at once in the list or in a sheet.
- **Give somebody more time** (UC-081): from the list or from their work.
- **Make an assignment**: it is adding an activity (UC-021).

## Lifecycles

A piece of work is a draft, handed in or given back. It goes from draft to handed in, back to draft when its author takes it back, and from handed in to given back; from there it is handed in again. Whether it is graded is not a state: it waits for a grade while the last one is older than what was handed in.

A copy of the assignment has its settings and no work; starting it again deletes the work with its files and grades. Work is what a grade of the academic record was given for, so it stays when an account is erased, and goes when its retention ends.

## Customisation (DEC-008)

| What | Where |
| --- | --- |
| Who hands in, looks at the work of others and grades | Roles, and the permissions of each activity |
| What people accept when they declare the work is their own | Setting of the campus `activity_assignment.campus_declaration`, and each assignment |
| The name of the type | Terminology layer |

## Contracts

| Kind | Items |
| --- | --- |
| Service API | `Assignments`: `assignment`, `save`, `take_back`, `workers`, `work_of`, `around`, `grade`, `grade_several`, `sheet`, `preview`, `archive`, `give_back`, `set_dates` |
| API | [assignment.openapi.yaml](../03-design/api/assignment.openapi.yaml); its settings are those of its course module |
| Events | `activity_assignment.handed_in`, `activity_assignment.returned`, `activity_assignment.commented`, and those of files, records and progress |
| Listens to | `activities.exception_changed` |
| Notifications | `activity_assignment.work_handed_in`, `activity_assignment.work_returned`, `activity_assignment.work_commented`, `activity_assignment.dates_given`, `activity_assignment.due_soon` |
| Jobs | `activity_assignment.tell_due_soon`, every hour |
| Permissions | `activity_assignment.submit`, `activity_assignment.submissions.view`, `activity_assignment.grade`, `activity_assignment.declaration.manage`; the dates of one person, `activities.exception.manage` |
| Personal data | The work of each person, its grade and history, and what they graded: given to them, and kept as part of the academic record |
| Data | [assignment data model](../03-design/data-model/assignment.md) |

## Open questions

| ID | Question | Blocks |
| --- | --- | --- |
| | None | |
