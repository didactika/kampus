---
id: UC-081
name: gradeAssignment
title: Grade an assignment
actor: Teacher
package: assignment
status: accepted
origin: requirements
sourceOfTruth: model
requirement: RF-052
includes: 
extends: 
---

# UC-081 Grade an assignment

| Overview | Requirements | Analysis | Design | Implementation | Tests |
| --- | --- | --- | --- | --- | --- |
| [Use cases](../../../01-requirements/use-case-overview.svg) | **Requirements** | [Analysis](../../../02-analysis/use-cases/gradeAssignment/README.md) | [Design](../../../03-design/use-cases/gradeAssignment/README.md) | [Implementation](../../../04-implementation/use-cases/gradeAssignment/README.md) | [Tests](../../../04-implementation/use-cases/gradeAssignment/README.md#tests) |

## Use-case information

| Field | Value |
| --- | --- |
| Actor | Teacher (with `activity_assignment.submissions.view` and `activity_assignment.grade` in the assignment) |
| Package | assignment |
| Goal | Read what each person handed in, grade it and tell them how to improve |
| Type | Primary, real |
| Level | User goal |
| Requirement | RF-052 |
| Domain entities | Assignment, work, grade, event of the history |

## Context

The work is in, or part of it, and the course waits for its grades.

## Preconditions

- The person looks at the work of others in the assignment.

## Postconditions

- Success: The grade is in the gradebook, its author reads it with what was said, and the history says who gave it
- Failure: The grade is the one there was

## Main flow

| Step | Actor | System |
| --- | --- | --- |
| 1 | Opens the submissions | Lists the people by name, or by when they handed in, with where the work of each stands, and how many wait for a grade (RN-286, RN-293) |
| 2 | Opens the work of somebody | Shows the text and the files, the grade there is and what happened to the work (RN-285, RN-290) |
| 3 | Writes the grade and what they say of it | Checks the range, keeps it and takes it to the gradebook in the same change (RN-287, RN-290) |

## Alternative flows

| ID | Starts at step | Condition | Behaviour | Ends |
| --- | --- | --- | --- | --- |
| A1 | 3 | Somebody else graded it, or its author handed in another version, meanwhile | Refuses it and shows the work and the grade there are (RN-289) | Continues at 2 |
| A2 | 3 | The gradebook is locked | Refuses it; neither place changes | Continues at 2 |
| A3 | 2 | The work is not finished | The teacher gives it back with a note, and it is open again for its author (RN-291) | Continues at 1 |
| A4 | 2 | The person handed nothing in | They may be graded all the same (RN-287) | Continues at 3 |
| A5 | 2 | It is a draft its author may still change | Says that there is a draft, without showing it (RN-285) | Continues at 1 |
| A6 | 1 | They have the grades already, such as after an oral exam | They write them in the list, through its pages, and save them together; one that cannot be kept stays written, with why (RN-294) | Ends |
| A7 | 1 | They grade in a spreadsheet | They download the grades, write them and upload the file; they are shown what it changes and what is wrong with it, and save it (RN-295) | Ends |
| A8 | 1 | They read the work away from Kampus | They download the work of those in the list in one file (RN-296) | Continues at 1 |
| A9 | 1 or 2 | Somebody needs more time, or must hand in nothing else | They write the dates of that person, or close handing in for them and open it again later (RN-297); the person is told of their new dates (RN-298) | Continues where it was |

## Business rules

| ID | Rule |
| --- | --- |
| RN-285 | Drafts are private |
| RN-286 | Whose work is read |
| RN-287 | Grading |
| RN-288 | When the grade is read |
| RN-289 | Versions |
| RN-290 | History |
| RN-291 | Giving work back |
| RN-293 | Order of the list |
| RN-294 | Grading several at once |
| RN-295 | Sheet of grades |
| RN-296 | The work in one file |
| RN-297 | Dates of one person |
| RN-298 | What people are told |

## Specification

Behaviour source of truth: [specification.puml](./specification.puml)

![Specification](./specification.svg)

## Wireframes

![Wireframes](./wireframes.svg)

## Pending

| Question | Blocks |
| --- | --- |
| None | — |
