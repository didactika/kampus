---
id: UC-100
name: readReport
title: Read a report
actor: Teacher, Manager
package: reports
status: accepted
origin: requirements
sourceOfTruth: model
requirement: RF-082
includes: 
extends: 
---

# UC-100 Read a report

| Overview | Requirements | Analysis | Design | Implementation | Tests |
| --- | --- | --- | --- | --- | --- |
| [Use cases](../../../01-requirements/use-case-overview.svg) | **Requirements** | [Analysis](../../../02-analysis/use-cases/readReport/README.md) | [Design](../../../03-design/use-cases/readReport/README.md) | [Implementation](../../../04-implementation/use-cases/readReport/README.md) | [Tests](../../../04-implementation/use-cases/readReport/README.md#tests) |

## Use-case information

| Field | Value |
| --- | --- |
| Actor | Teacher (in their courses), Manager (in the campus) |
| Package | reports |
| Goal | Know how the people of a course, or of the campus, are doing |
| Type | Primary, real |
| Level | User goal |
| Requirement | RF-082 |
| Domain entities | Report, Report filter, Visit |

## Context

Somebody teaches a course and wants to know who has not come in, who took part in an activity or who completed the course; somebody runs a campus and wants to know who has not been in, how many came each month and where the storage went.

## Preconditions

- The person holds the permission of the report in the course or in the campus

## Postconditions

- Success: the person has read the rows they looked for, and nothing changed
- Failure: nothing is told and nothing changes

## Main flow

| Step | Actor | System |
| --- | --- | --- |
| 1 | Opens the reports of a course, or those of the campus | Lists the reports the person may read there (RN-326) |
| 2 | Chooses one | Shows its first page, a row for each person, month or course, always in the same order |
| 3 | Narrows it: a name, some days, a group, an activity or where people stand | Shows only those rows, and says so |
| 4 | Goes on to the next page | Shows the rows that follow, in the same time however many there are |

## Alternative flows

| ID | Starts at step | Condition | Behaviour | Ends |
| --- | --- | --- | --- | --- |
| A1 | 1 | The groups of the course are separate and the person sees only theirs | Tells only of the people of their groups (RN-327) | Continues at 2 |
| A2 | 2 | Nothing was recorded of somebody | Says since when it is recorded, and never that it did not happen (RN-328) | Continues at 3 |
| A3 | 2 | The report needs an activity | Asks for one before it shows any row | Continues at 3 |
| A4 | 3 | What was asked is not something the report takes | Refuses it and says which part | The rows shown stay |

## Business rules

| ID | Rule |
| --- | --- |
| RN-326 | Who reads each report |
| RN-327 | Whom a report of a course tells of, and which activities it names |
| RN-328 | What a report cannot know |
| RN-329 | Who took part in an activity |
| RN-331 | Days and months are those of the campus |

## Specification

Behaviour source of truth: [specification.puml](./specification.puml)

![Specification](./specification.svg)

## Wireframes

![Wireframes](./wireframes.svg)

## Pending

| Question | Blocks |
| --- | --- |
| None | — |
