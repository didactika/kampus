---
id: UC-073
name: startDiscussion
title: Start a discussion
actor: Student
package: forum
status: accepted
origin: requirements
sourceOfTruth: model
requirement: RF-052
includes: 
extends: 
---

# UC-073 Start a discussion

| Overview | Requirements | Analysis | Design | Implementation | Tests |
| --- | --- | --- | --- | --- | --- |
| [Use cases](../../../01-requirements/use-case-overview.svg) | **Requirements** | [Analysis](../../../02-analysis/use-cases/startDiscussion/README.md) | [Design](../../../03-design/use-cases/startDiscussion/README.md) | [Implementation](../../../04-implementation/use-cases/startDiscussion/README.md) | [Tests](../../../04-implementation/use-cases/startDiscussion/README.md#tests) |

## Use-case information

| Field | Value |
| --- | --- |
| Actor | Student (with `activity_forum.discussion.start` in the forum), or whoever teaches (with `activity_forum.discussion.lead`) |
| Package | forum |
| Goal | Ask or tell something to the course, or to a group |
| Type | Primary, real |
| Level | User goal |
| Requirement | RF-052 |
| Domain entities | Discussion, message |

## Context

Somebody does not understand an exercise. The teacher announces that the exam moves, to each group with its own date.

## Preconditions

- The person may open the forum.
- The forum is open for them to write.

## Postconditions

- Success: the discussion is there for whoever may read it, and its author took part
- Failure: nothing changes

## Main flow

| Step | Actor | System |
| --- | --- | --- |
| 1 | Asks to start a discussion | Offers a title, a text and files and, where groups count, for which of them it is (RN-341) |
| 2 | Writes it and sends it | Checks it, keeps it once however many times it was sent (RN-351), counts that they took part (RN-350) and shows it |

## Alternative flows

| ID | Starts at step | Condition | Behaviour | Ends |
| --- | --- | --- | --- | --- |
| A1 | 1 | They may not start one | Does not offer it, and says why: the forum is closed, they started theirs or they wrote as much as they may (RN-340, RN-347) | Without changes |
| A2 | 2 | It is for several groups | Makes one in each, with its own files (RN-341) | Without changes |
| A3 | 2 | It has no title or no text, or a file is too large | Says what is wrong, beside it | Continues at 2 |

## Business rules

| ID | Rule |
| --- | --- |
| RN-340 | Who starts discussions |
| RN-341 | For whom it is |
| RN-347 | Until when, and how many messages |
| RN-350 | Progress |
| RN-351 | Sent twice, written once |

## Specification

Behaviour source of truth: [specification.puml](./specification.puml)

![Specification](./specification.svg)

## Wireframes

![Wireframes](./wireframes.svg)

## Pending

| Question | Blocks |
| --- | --- |
| None | — |
