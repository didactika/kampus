---
id: UC-061
name: resetActivity
title: Start an activity again
actor: Teacher
package: activities
status: accepted
origin: requirements
sourceOfTruth: model
requirement: RF-053
includes: 
extends: 
---

# UC-061 Start an activity again

| Overview | Requirements | Analysis | Design | Implementation | Tests |
| --- | --- | --- | --- | --- | --- |
| [Use cases](../../../01-requirements/use-case-overview.svg) | **Requirements** | [Analysis](../../../02-analysis/use-cases/resetActivity/README.md) | [Design](../../../03-design/use-cases/resetActivity/README.md) | [Implementation](../../../04-implementation/use-cases/resetActivity/README.md) | [Tests](../../../04-implementation/use-cases/resetActivity/README.md#tests) |

## Use-case information

| Field | Value |
| --- | --- |
| Actor | Teacher (with `activities.module.manage` in the activity) |
| Package | activities |
| Goal | Use the same activity with other people, without what those before did |
| Type | Primary, real |
| Level | User goal |
| Requirement | RF-053 |
| Domain entities | Course module, exception, grade, state of progress |

## Context

A course is given again, or an activity was tried before the course began. What the teacher prepared is worth keeping; what people did in it is not.

## Preconditions

- The activity is in its course, not in the recycle bin.

## Postconditions

- Success: nobody has done anything in the activity, which keeps its settings, its files, its conditions, its permissions, its exceptions and its grade items
- Failure: nothing changes

## Main flow

| Step | Actor | System |
| --- | --- | --- |
| 1 | Chooses to start the activity again | Tells what goes and what stays, and asks for confirmation |
| 2 | Confirms | Takes away, in one transaction, what its type keeps of people, their grades in it and their progress in it (RN-236), and records who did it |

## Alternative flows

| ID | Starts at step | Condition | Behaviour | Ends |
| --- | --- | --- | --- | --- |
| A1 | 2 | A grade of the activity is locked | Refuses it and says so; nothing is taken away | Without changes |
| A2 | 2 | The type fails to take away what it keeps | Nothing is taken away | Without changes |

## Business rules

| ID | Rule |
| --- | --- |
| RN-235 | One transaction for everything that is kept about an activity |
| RN-236 | What goes and what stays |

## Specification

Behaviour source of truth: [specification.puml](./specification.puml)

![Specification](./specification.svg)

## Wireframes

![Wireframes](./wireframes.svg)

## Pending

| Question | Blocks |
| --- | --- |
| None | — |
