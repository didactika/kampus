---
id: UC-076
name: followForum
title: Follow a forum
actor: Student
package: forum
status: accepted
origin: requirements
sourceOfTruth: model
requirement: RF-052
includes: 
extends: 
---

# UC-076 Follow a forum

| Overview | Requirements | Analysis | Design | Implementation | Tests |
| --- | --- | --- | --- | --- | --- |
| [Use cases](../../../01-requirements/use-case-overview.svg) | **Requirements** | [Analysis](../../../02-analysis/use-cases/followForum/README.md) | [Design](../../../03-design/use-cases/followForum/README.md) | [Implementation](../../../04-implementation/use-cases/followForum/README.md) | [Tests](../../../04-implementation/use-cases/followForum/README.md#tests) |

## Use-case information

| Field | Value |
| --- | --- |
| Actor | Student (or anybody who may open the forum) |
| Package | forum |
| Goal | Be told of what matters to them in a forum, and of nothing else |
| Type | Primary, real |
| Level | User goal |
| Requirement | RF-052 |
| Domain entities | Forum, discussion, following |

## Context

A learner asked something and wants to know when somebody answers. Another one takes part in ten forums and wants one notice a day.

## Preconditions

- The person may open the forum.

## Postconditions

- Success: they are told of what they chose, once each and only of what they would find
- Failure: nothing changes

## Main flow

| Step | Actor | System |
| --- | --- | --- |
| 1 | Opens the notices of the forum | Shows what they are told of now: what the forum says until they choose (RN-352) |
| 2 | Chooses the discussions they follow, each new one too, or every message | Keeps it for that forum |
| 3 | — | When something is written, tells those who follow it and would find it (RN-353) |

## Alternative flows

| ID | Starts at step | Condition | Behaviour | Ends |
| --- | --- | --- | --- | --- |
| A1 | 1 | They write in a discussion, or press to follow it | Follows that discussion, unless they had said that they do not want to hear of it (RN-352) | Continues at 3 |
| A2 | 2 | Everybody is told of what starts in the forum | Does not offer less than that, and says why (RN-352) | Without changes |
| A3 | 2 | They want one notice a day | Keeps what happens in all their forums and tells it once, at the end of the day (RN-354) | Without changes |
| A4 | 3 | It was deleted, they have read it or it waits for their answer | Tells them nothing (RN-353) | Without changes |

## Business rules

| ID | Rule |
| --- | --- |
| RN-352 | What each person is told of |
| RN-353 | Who is told of a message |
| RN-354 | Once a day |

## Specification

Behaviour source of truth: [specification.puml](./specification.puml)

![Specification](./specification.svg)

## Wireframes

![Wireframes](./wireframes.svg)

## Pending

| Question | Blocks |
| --- | --- |
| None | — |
