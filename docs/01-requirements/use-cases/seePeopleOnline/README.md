---
id: UC-104
name: seePeopleOnline
title: See who is in the course now
actor: Teacher
package: activities
status: accepted
origin: requirements
sourceOfTruth: model
requirement: RF-086
includes: 
extends: 
---

# UC-104 See who is in the course now

| Overview | Requirements | Analysis | Design | Implementation | Tests |
| --- | --- | --- | --- | --- | --- |
| [Use cases](../../../01-requirements/use-case-overview.svg) | **Requirements** | [Analysis](../../../02-analysis/use-cases/seePeopleOnline/README.md) | [Design](../../../03-design/use-cases/seePeopleOnline/README.md) | [Implementation](../../../04-implementation/use-cases/seePeopleOnline/README.md) | [Tests](../../../04-implementation/use-cases/seePeopleOnline/README.md#tests) |

## Use-case information

| Field | Value |
| --- | --- |
| Actor | Teacher |
| Package | activities |
| Goal | Know who is there before writing to them or starting something with them |
| Type | Primary, real |
| Level | User goal |
| Requirement | RF-086 |
| Domain entities | Visit, Participation, Preference |

## Context

Before a session a teacher opens the course and wants to know who is already there, without asking one by one.

## Preconditions

- The page of the course shows the widget People online
- The person holds `enrol.enrolment.read` in the course

## Postconditions

- Success: the page tells who opened something of the course within the last five minutes, by name
- Failure: nothing is told, and the page of the course is the same without it

## Main flow

| Step | Actor | System |
| --- | --- | --- |
| 1 | Opens the course | Tells how many people were in it within the last five minutes and the first of them by name, leaving out whoever asks (RN-337) |
| 2 | Reads who is there | Keeps nothing of who looked |

## Alternative flows

| ID | Starts at step | Condition | Behaviour | Ends |
| --- | --- | --- | --- | --- |
| A1 | 1 | The person may not see the people of the course | Shows the page without the widget (RN-337) | Ends |
| A2 | 1 | The course works in separate groups and the person sees only theirs | Tells only of the people of their groups | Continues at 2 |
| A3 | 1 | Somebody chose not to be shown | Leaves them out, of the list and of how many there are (RN-337) | Continues at 2 |
| A4 | 1 | Nobody else is there | Says so | Ends |

## Business rules

| ID | Rule |
| --- | --- |
| RN-337 | Who is told to be online, to whom, and who is left out |
| RN-320 | When a visit is left |

## Specification

Behaviour source of truth: [specification.puml](./specification.puml)

![Specification](./specification.svg)

## Wireframes

![Wireframes](./wireframes.svg)

## Pending

| Question | Blocks |
| --- | --- |
| None | — |
