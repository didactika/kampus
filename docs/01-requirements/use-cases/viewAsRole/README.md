---
id: UC-005
name: viewAsRole
title: View a scope as another role
actor: Teacher,Manager
package: access
status: accepted
origin: requirements
sourceOfTruth: model
requirement: RF-023
includes: 
extends: 
---

# UC-005 View a scope as another role

| Overview | Requirements | Analysis | Design | Implementation | Tests |
| --- | --- | --- | --- | --- | --- |
| [Use cases](../../../01-requirements/use-case-overview.svg) | **Requirements** | [Analysis](../../../02-analysis/use-cases/viewAsRole/README.md) | [Design](../../../03-design/use-cases/viewAsRole/README.md) | [Implementation](../../../04-implementation/use-cases/viewAsRole/README.md) | [Tests](../../../04-implementation/use-cases/viewAsRole/README.md#tests) |

## Use-case information

| Field | Value |
| --- | --- |
| Actor | Teacher, Manager, Section leader (with `access.view_as` in the scope and an allowance for the role) |
| Package | access |
| Goal | See a course, section or activity exactly as a learner, assistant or reviewer sees it |
| Type | Primary, real |
| Level | User goal |
| Requirement | RF-023 |
| Domain entities | View-as session, Role, Scope |

## Context

Teachers check what learners see before opening a section; managers check what a reviewer can reach. Viewing as never lets the person act as the other role.

## Preconditions

- The actor holds `access.view_as` in the scope and may view as the role (RN-018).
- The actor works in a browser and signed in, or proved their password again, a moment ago (RN-032).

## Postconditions

- Success: a read-only session for the role in the scope and below; `access.view_as_started` is recorded in the audit log.
- Failure: no change.

## Main flow

| Step | Actor | System |
| --- | --- | --- |
| 1 | Chooses "view as" and a role in a scope: a course, a category, or a course from the row of a participant with the role they hold | Checks RN-018 and starts the session; a bar on every page says the role, the place and until when, and offers to leave |
| 2 | Browses | Every check uses only that role, read permissions only, inside the scope |
| 3 | Ends the session | Records `access.view_as_ended` and shows the page with the actor's own roles |

## Alternative flows

| ID | Starts at step | Condition | Behaviour | Ends |
| --- | --- | --- | --- | --- |
| A1 | 2 | The person tries to change something, in the scope or anywhere else | Refused: the session is read-only | Failure |
| A2 | 2 | The person leaves the scope | The session ends automatically | Success |
| A3 | 2 | An hour goes by, or the person signs out | The session ends automatically | Success |
| A4 | 1 | The role comes from the row of a participant | The course is seen with that role; nothing of the participant is shown | Success |

## Business rules

| ID | Rule |
| --- | --- |
| RN-018 | View as: read-only, limited to the scope, audited |
| RN-019 | Explanations show the role being viewed |

## Specification

Behaviour source of truth: [specification.puml](./specification.puml)

![Specification](./specification.svg)

## Wireframes

![Wireframes](./wireframes.svg)

## Pending

| Question | Blocks |
| --- | --- |
| None | — |
