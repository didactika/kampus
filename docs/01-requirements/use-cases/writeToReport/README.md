---
id: UC-102
name: writeToReport
title: Write to the people of a report
actor: Teacher, Manager
package: reports
status: accepted
origin: requirements
sourceOfTruth: model
requirement: RF-084
includes: 
extends: 
---

# UC-102 Write to the people of a report

| Overview | Requirements | Analysis | Design | Implementation | Tests |
| --- | --- | --- | --- | --- | --- |
| [Use cases](../../../01-requirements/use-case-overview.svg) | **Requirements** | [Analysis](../../../02-analysis/use-cases/writeToReport/README.md) | [Design](../../../03-design/use-cases/writeToReport/README.md) | [Implementation](../../../04-implementation/use-cases/writeToReport/README.md) | [Tests](../../../04-implementation/use-cases/writeToReport/README.md#tests) |

## Use-case information

| Field | Value |
| --- | --- |
| Actor | Teacher (in their courses), Manager (in the campus) |
| Package | reports |
| Goal | Reach at once those who have not come in, or have not handed in their work |
| Type | Primary, real |
| Level | User goal |
| Requirement | RF-084 |
| Domain entities | Report, Conversation, Message |

## Context

A report shows twelve people who have not taken part in an activity. Whoever teaches wants to remind them, without writing twelve times and without any of them knowing that they are in a list, nor who else is.

## Preconditions

- The person may read the report, which is one of people
- The person holds `notify.message.many` there

## Postconditions

- Success: each person reached has the message in their own conversation with whoever wrote, and is told of it as of any other
- Failure: nobody receives anything, and the page says why

## Main flow

| Step | Actor | System |
| --- | --- | --- |
| 1 | Narrows the report to the people they want to reach and presses Write to them | Says how many people are in the list and that they are not told so |
| 2 | Writes the message and sends it | Reads the report again with the rights of the person, and sends the message to each apart (RN-332) |
| 3 | Reads how many it was sent to | Tells how many it could not be sent to, without naming them |

## Alternative flows

| ID | Starts at step | Condition | Behaviour | Ends |
| --- | --- | --- | --- | --- |
| A1 | 1 | The list has more than 500 people | Says so where the message would be opened, and asks to narrow the report; a list that grew meanwhile is refused when it is sent (RN-333) | Continues at 1 |
| A2 | 2 | The person wrote to many people within the last hour | Asks them to wait (RN-333) | Ends |
| A3 | 2 | The rules of messages do not let the person write to somebody of the list | Leaves them out and counts them | Continues at 3 |

## Business rules

| ID | Rule |
| --- | --- |
| RN-332 | What the people of a report receive, and what they are not told |
| RN-333 | To how many people at once |
| RN-153 | Who may write to whom |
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
