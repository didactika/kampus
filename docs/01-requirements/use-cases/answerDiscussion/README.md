---
id: UC-074
name: answerDiscussion
title: Answer in a discussion
actor: Student
package: forum
status: accepted
origin: requirements
sourceOfTruth: model
requirement: RF-052
includes: 
extends: 
---

# UC-074 Answer in a discussion

| Overview | Requirements | Analysis | Design | Implementation | Tests |
| --- | --- | --- | --- | --- | --- |
| [Use cases](../../../01-requirements/use-case-overview.svg) | **Requirements** | [Analysis](../../../02-analysis/use-cases/answerDiscussion/README.md) | [Design](../../../03-design/use-cases/answerDiscussion/README.md) | [Implementation](../../../04-implementation/use-cases/answerDiscussion/README.md) | [Tests](../../../04-implementation/use-cases/answerDiscussion/README.md#tests) |

## Use-case information

| Field | Value |
| --- | --- |
| Actor | Student (with `activity_forum.message.answer` in the forum) |
| Package | forum |
| Goal | Say something about what others said |
| Type | Primary, real |
| Level | User goal |
| Requirement | RF-052 |
| Domain entities | Discussion, message |

## Context

Somebody knows the answer to a doubt of another person, and writes it from their phone.

## Preconditions

- The person reads the discussion.

## Postconditions

- Success: the answer is under what it answers
- Failure: the discussion is as it was

## Main flow

| Step | Actor | System |
| --- | --- | --- |
| 1 | Answers the discussion, or a message in it | Offers a text and files under it |
| 2 | Writes it and sends it | Gives it the next number of the discussion (RN-343), keeps it once (RN-351), counts that they took part (RN-350) and shows it in its place |

## Alternative flows

| ID | Starts at step | Condition | Behaviour | Ends |
| --- | --- | --- | --- | --- |
| A1 | 1 | Whoever teaches answers one person alone | Says who will read it, and keeps it for the two of them (RN-346) | Continues at 2 |
| A2 | 2 | It is a question | Shows the answers of the others from then on (RN-342) | Without changes |
| A3 | 2 | The person changes or deletes what they wrote | Lets them for some minutes, and to delete it while nobody answered (RN-345) | Without changes |
| A4 | 1 | The discussion or the forum is closed | Offers nothing and says so (RN-347) | Without changes |
| A5 | 2 | The message they answer was deleted meanwhile | Says so and keeps what they wrote | Continues at 1 |

## Business rules

| ID | Rule |
| --- | --- |
| RN-342 | Answers that wait |
| RN-343 | Number and place |
| RN-345 | Changing and deleting |
| RN-346 | To one person alone |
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
