---
id: UC-064
name: openLink
title: Open a link of a course
actor: Student
package: materials
status: accepted
origin: requirements
sourceOfTruth: model
requirement: RF-052
includes: 
extends: 
---

# UC-064 Open a link of a course

| Overview | Requirements | Analysis | Design | Implementation | Tests |
| --- | --- | --- | --- | --- | --- |
| [Use cases](../../../01-requirements/use-case-overview.svg) | **Requirements** | [Analysis](../../../02-analysis/use-cases/openLink/README.md) | [Design](../../../03-design/use-cases/openLink/README.md) | [Implementation](../../../04-implementation/use-cases/openLink/README.md) | [Tests](../../../04-implementation/use-cases/openLink/README.md#tests) |

## Use-case information

| Field | Value |
| --- | --- |
| Actor | Student (anybody who may open the link) |
| Package | materials |
| Goal | Reach what the course recommends elsewhere |
| Type | Primary, real |
| Level | User goal |
| Requirement | RF-052 |
| Domain entities | Link |

## Context

The course sends people to a museum, a video or a mail address, with a few words on why.

## Preconditions

- The person may open the activity.

## Postconditions

- Success: the address is open where the teacher chose, and the activity is noted as opened
- Failure: nothing changes

## Main flow

| Step | Actor | System |
| --- | --- | --- |
| 1 | Opens the activity | Shows what the course says of it, the site and, when the teacher chose so and the campus allows the site, the site itself inside the page (RN-250) |
| 2 | Presses the link | Opens it in a new tab, or in the same one when the teacher chose so |

## Alternative flows

| ID | Starts at step | Condition | Behaviour | Ends |
| --- | --- | --- | --- | --- |
| A1 | 1 | The campus does not allow the site inside its pages | Offers it in a new tab, and tells whoever builds the course why | Continues at 2 |
| A2 | 1 | The site refuses to be shown in others | The button to open it apart is always there | Continues at 2 |

## Business rules

| ID | Rule |
| --- | --- |
| RN-249 | The addresses a link may have |
| RN-250 | Sites shown inside a page |

## Specification

Behaviour source of truth: [specification.puml](./specification.puml)

![Specification](./specification.svg)

## Wireframes

![Wireframes](./wireframes.svg)

## Pending

| Question | Blocks |
| --- | --- |
| None | — |
