---
id: UC-072
name: readForum
title: Read a forum
actor: Student
package: forum
status: accepted
origin: requirements
sourceOfTruth: model
requirement: RF-052
includes: 
extends: 
---

# UC-072 Read a forum

| Overview | Requirements | Analysis | Design | Implementation | Tests |
| --- | --- | --- | --- | --- | --- |
| [Use cases](../../../01-requirements/use-case-overview.svg) | **Requirements** | [Analysis](../../../02-analysis/use-cases/readForum/README.md) | [Design](../../../03-design/use-cases/readForum/README.md) | [Implementation](../../../04-implementation/use-cases/readForum/README.md) | [Tests](../../../04-implementation/use-cases/readForum/README.md#tests) |

## Use-case information

| Field | Value |
| --- | --- |
| Actor | Student (or anybody who may open the forum) |
| Package | forum |
| Goal | Find what is new and what was said about something |
| Type | Primary, real |
| Level | User goal |
| Requirement | RF-052 |
| Domain entities | Forum, discussion, message, reading |

## Context

The person comes back after some days. There are forty discussions, and one of them has two hundred answers.

## Preconditions

- The person may open the forum.

## Postconditions

- Success: what they were shown is read, and the rest is still to be read
- Failure: nothing changes

## Main flow

| Step | Actor | System |
| --- | --- | --- |
| 1 | Opens the forum | Shows the discussions they read (RN-341), those that go first and then by their last message, each with how much of it is new (RN-344) |
| 2 | Opens a discussion | Shows its first message and its answers from the first one that was not read, each followed by those that hang from it (RN-343) |
| 3 | Goes on reading | Brings the messages before or after, and notes what was shown (RN-344) |

## Alternative flows

| ID | Starts at step | Condition | Behaviour | Ends |
| --- | --- | --- | --- | --- |
| A1 | 1 | The person searches for some words | Shows the latest messages that have them, among those they read (RN-349) | Continues at 2 |
| A2 | 1 | The person has nothing to do with what is there | Notes that everything was read | Without changes |
| A3 | 2 | It is a question and they have not answered it | Shows the question, and says that the answers of the others are read after giving one (RN-342) | Without changes |
| A4 | 1 | The forum is one discussion | Shows it at once, that of their group where groups count (RN-340) | Continues at 3 |

## Business rules

| ID | Rule |
| --- | --- |
| RN-340 | Kinds |
| RN-341 | Groups |
| RN-342 | Answers that wait |
| RN-343 | Order of the messages |
| RN-344 | What was read |
| RN-349 | Search |

## Specification

Behaviour source of truth: [specification.puml](./specification.puml)

![Specification](./specification.svg)

## Wireframes

![Wireframes](./wireframes.svg)

## Pending

| Question | Blocks |
| --- | --- |
| None | — |
