---
id: UC-101
name: exportReport
title: Take a report to a file
actor: Teacher, Manager
package: reports
status: accepted
origin: requirements
sourceOfTruth: model
requirement: RF-083
includes: 
extends: 
---

# UC-101 Take a report to a file

| Overview | Requirements | Analysis | Design | Implementation | Tests |
| --- | --- | --- | --- | --- | --- |
| [Use cases](../../../01-requirements/use-case-overview.svg) | **Requirements** | [Analysis](../../../02-analysis/use-cases/exportReport/README.md) | [Design](../../../03-design/use-cases/exportReport/README.md) | [Implementation](../../../04-implementation/use-cases/exportReport/README.md) | [Tests](../../../04-implementation/use-cases/exportReport/README.md#tests) |

## Use-case information

| Field | Value |
| --- | --- |
| Actor | Teacher (in their courses), Manager (in the campus) |
| Package | reports |
| Goal | Have a whole report in a spreadsheet |
| Type | Primary, real |
| Level | User goal |
| Requirement | RF-083 |
| Domain entities | Report, Report export |

## Context

The board of the school asks for the list of who completed the course, or somebody wants to work with the rows on their own. The report may have thousands of rows, so nobody waits for it in front of the page.

## Preconditions

- The person may read the report
- The person holds `reports.export` there

## Postconditions

- Success: a file with every row is the person's for a week
- Failure: the request says why it could not be written, and the others go on

## Main flow

| Step | Actor | System |
| --- | --- | --- |
| 1 | Presses Export in a report, narrowed or not | Notes the request with the same choices and answers at once |
| 2 | Goes on with something else | Writes the file with what the person may read at that moment, in their language and the time zone of the campus (RN-330) |
| 3 | Opens the file | Gives it to them alone |

## Alternative flows

| ID | Starts at step | Condition | Behaviour | Ends |
| --- | --- | --- | --- | --- |
| A1 | 1 | Five files of the person are still being written | Asks them to wait for one | The report stays on the page |
| A2 | 2 | The person lost the permission meanwhile | Writes nothing and says why in the list of their files | Ends |
| A3 | 2 | The report has more rows than a file may have | Says so, so that they narrow it | Ends |
| A4 | 3 | A week went by | The file is gone; they may ask for another | Ends |

## Business rules

| ID | Rule |
| --- | --- |
| RN-330 | How a report is taken to a file |
| RN-327 | Whom a report of a course tells of |

## Specification

Behaviour source of truth: [specification.puml](./specification.puml)

![Specification](./specification.svg)

## Wireframes

![Wireframes](./wireframes.svg)

## Pending

| Question | Blocks |
| --- | --- |
| None | — |
