---
id: UC-080
name: handInAssignment
title: Hand in an assignment
actor: Student
package: assignment
status: accepted
origin: requirements
sourceOfTruth: model
requirement: RF-052
includes: 
extends: 
---

# UC-080 Hand in an assignment

| Overview | Requirements | Analysis | Design | Implementation | Tests |
| --- | --- | --- | --- | --- | --- |
| [Use cases](../../../01-requirements/use-case-overview.svg) | **Requirements** | [Analysis](../../../02-analysis/use-cases/handInAssignment/README.md) | [Design](../../../03-design/use-cases/handInAssignment/README.md) | [Implementation](../../../04-implementation/use-cases/handInAssignment/README.md) | [Tests](../../../04-implementation/use-cases/handInAssignment/README.md#tests) |

## Use-case information

| Field | Value |
| --- | --- |
| Actor | Student (with `activity_assignment.submit` in the assignment) |
| Package | assignment |
| Goal | Hand in their work before it is due, and know that it arrived |
| Type | Primary, real |
| Level | User goal |
| Requirement | RF-052 |
| Domain entities | Assignment, work, file, event of the history |

## Context

The course asks for some work: an essay, an exercise on paper that is photographed, a project.

## Preconditions

- The person may open the assignment.

## Postconditions

- Success: The work is handed in with its files, whoever teaches finds it waiting for a grade, and it counts for the progress of the person
- Failure: The work is as it was, and what the person wrote is still on their screen

## Main flow

| Step | Actor | System |
| --- | --- | --- |
| 1 | Opens the assignment | Shows what is asked for, until when, and the work the person has (RN-280, RN-281) |
| 2 | Writes the text and adds the files | Keeps them as a draft when the assignment has drafts (RN-282) |
| 3 | Hands it in | Checks the dates and what the work lacks, hands it in and writes it down in the history (RN-284, RN-290, RN-292) |

## Alternative flows

| ID | Starts at step | Condition | Behaviour | Ends |
| --- | --- | --- | --- | --- |
| A1 | 3 | The work is empty, too long, or is not declared as their own | Says what is missing; the draft stays | Continues at 2 |
| A2 | 1 | It is not open yet, or the last moment passed | Shows the work without a way to change it, and says why | Without changes |
| A3 | 3 | It was changed from another device meanwhile | Refuses it and shows the work as it is | Continues at 2 |
| A4 | 3 | The person takes it back | It is a draft again until they hand it in (RN-283) | Continues at 2 |
| A5 | 1 | It was given back | Shows what is left to do, and is open again (RN-291) | Continues at 2 |

## Business rules

| ID | Rule |
| --- | --- |
| RN-280 | What is asked for |
| RN-281 | Dates |
| RN-282 | Drafts |
| RN-283 | Taking it back |
| RN-284 | What is checked |
| RN-289 | Versions |
| RN-290 | History |
| RN-292 | Progress |

## Specification

Behaviour source of truth: [specification.puml](./specification.puml)

![Specification](./specification.svg)

## Wireframes

![Wireframes](./wireframes.svg)

## Pending

| Question | Blocks |
| --- | --- |
| None | — |
