---
id: UC-075
name: keepForumInOrder
title: Keep a forum in order
actor: Teacher
package: forum
status: accepted
origin: requirements
sourceOfTruth: model
requirement: RF-052
includes: 
extends: 
---

# UC-075 Keep a forum in order

| Overview | Requirements | Analysis | Design | Implementation | Tests |
| --- | --- | --- | --- | --- | --- |
| [Use cases](../../../01-requirements/use-case-overview.svg) | **Requirements** | [Analysis](../../../02-analysis/use-cases/keepForumInOrder/README.md) | [Design](../../../03-design/use-cases/keepForumInOrder/README.md) | [Implementation](../../../04-implementation/use-cases/keepForumInOrder/README.md) | [Tests](../../../04-implementation/use-cases/keepForumInOrder/README.md#tests) |

## Use-case information

| Field | Value |
| --- | --- |
| Actor | Teacher (with `activity_forum.discussion.pin`, `activity_forum.discussion.close` and `activity_forum.message.manage`) |
| Package | forum |
| Goal | Have what matters first, and nothing that should not be there |
| Type | Primary, real |
| Level | User goal |
| Requirement | RF-052 |
| Domain entities | Discussion, message |

## Context

The rules of the forum have to be the first thing people read, a discussion has been answered and somebody insulted another person.

## Preconditions

- The teacher may open the forum.

## Postconditions

- Success: the discussion or the message is as the teacher left it, and the log tells who did it
- Failure: nothing changes

## Main flow

| Step | Actor | System |
| --- | --- | --- |
| 1 | Chooses a discussion or a message | Offers what may be done with it |
| 2 | Puts it before the others, or closes it | Shows it first (RN-348), or says that nobody writes in it any more (RN-347) |

## Alternative flows

| ID | Starts at step | Condition | Behaviour | Ends |
| --- | --- | --- | --- | --- |
| A1 | 2 | They delete a message | Asks, and takes it away; one with answers leaves its place without its text (RN-345) | Without changes |
| A2 | 2 | They change a message, or look at what it was before | Keeps what there was and says who changed it and when (RN-345) | Without changes |
| A3 | 2 | They delete the message that starts a discussion | Asks, saying that all of it goes, and deletes it (RN-345) | Without changes |
| A3 | 2 | They open a closed discussion | Lets people write in it again | Without changes |

## Business rules

| ID | Rule |
| --- | --- |
| RN-345 | Changing and deleting |
| RN-347 | Closed discussions |
| RN-348 | What goes first |

## Specification

Behaviour source of truth: [specification.puml](./specification.puml)

![Specification](./specification.svg)

## Wireframes

![Wireframes](./wireframes.svg)

## Pending

| Question | Blocks |
| --- | --- |
| None | — |
