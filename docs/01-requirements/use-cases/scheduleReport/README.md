---
id: UC-103
name: scheduleReport
title: Send a report by email each week or month
actor: Teacher, Manager
package: reports
status: accepted
origin: requirements
sourceOfTruth: model
requirement: RF-085
includes: 
extends: 
---

# UC-103 Send a report by email each week or month

| Overview | Requirements | Analysis | Design | Implementation | Tests |
| --- | --- | --- | --- | --- | --- |
| [Use cases](../../../01-requirements/use-case-overview.svg) | **Requirements** | [Analysis](../../../02-analysis/use-cases/scheduleReport/README.md) | [Design](../../../03-design/use-cases/scheduleReport/README.md) | [Implementation](../../../04-implementation/use-cases/scheduleReport/README.md) | [Tests](../../../04-implementation/use-cases/scheduleReport/README.md#tests) |

## Use-case information

| Field | Value |
| --- | --- |
| Actor | Teacher (in their courses), Manager (in the campus) |
| Package | reports |
| Goal | Have a report arrive on its own, for oneself and for whoever else follows it |
| Type | Primary, real |
| Level | User goal |
| Requirement | RF-085 |
| Domain entities | Report, Report schedule, Report export, Notification |

## Context

Each Monday the coordinator of a course opens the same report, narrows it the same way and takes it to a file, and sends it on to two colleagues. They want it to reach the three of them on its own, each with what they may see.

## Preconditions

- The person may read the report and holds `reports.export` there

## Postconditions

- Success: on the day chosen each person who receives it has a file of their own and is told of it by email, with the way to the report
- Failure: nothing is arranged, and the page says what to change

## Main flow

| Step | Actor | System |
| --- | --- | --- |
| 1 | Narrows the report and presses Send by email | Asks how often and to whom, and finds only those who may read the report and take it to a file (RN-334) |
| 2 | Chooses each Monday or the first of each month, and the people | Keeps it with what the report is narrowed by, and says when it goes next |
| 3 | Goes on with something else | On that day writes a file for each person, with their own rights, of the week or the month that ended (RN-335) |
| 4 | Receives the email and opens the report | Shows it with its file, which is kept for a week |

## Alternative flows

| ID | Starts at step | Condition | Behaviour | Ends |
| --- | --- | --- | --- | --- |
| A1 | 2 | Somebody chosen may no longer read the report, or there are more than fifty | Refuses it and says so (RN-334) | Continues at 2 |
| A2 | 3 | Somebody who receives it may no longer read it | Sends them nothing, sends it to the others, and tells whoever arranged it who was left out (RN-336) | Continues at 4 |
| A3 | 3 | Whoever arranged it may no longer read it | Sends it no more, and tells them (RN-336) | Ends |
| A4 | 1 | The person changes or stops one they arranged | Keeps the change, or sends it no more | Ends |

## Business rules

| ID | Rule |
| --- | --- |
| RN-334 | Who has a report sent, and to whom |
| RN-335 | When it goes, what it tells of and with whose rights |
| RN-336 | What happens when somebody may no longer read it |
| RN-330 | How a report is taken to a file |

## Specification

Behaviour source of truth: [specification.puml](./specification.puml)

![Specification](./specification.svg)

## Wireframes

![Wireframes](./wireframes.svg)

## Pending

| Question | Blocks |
| --- | --- |
| None | — |
