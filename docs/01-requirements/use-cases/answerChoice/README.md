---
id: UC-067
name: answerChoice
title: Answer a choice
actor: Student
package: choice
status: accepted
origin: requirements
sourceOfTruth: model
requirement: RF-052
includes: 
extends: 
---

# UC-067 Answer a choice

| Overview | Requirements | Analysis | Design | Implementation | Tests |
| --- | --- | --- | --- | --- | --- |
| [Use cases](../../../01-requirements/use-case-overview.svg) | **Requirements** | [Analysis](../../../02-analysis/use-cases/answerChoice/README.md) | [Design](../../../03-design/use-cases/answerChoice/README.md) | [Implementation](../../../04-implementation/use-cases/answerChoice/README.md) | [Tests](../../../04-implementation/use-cases/answerChoice/README.md#tests) |

## Use-case information

| Field | Value |
| --- | --- |
| Actor | Student (with `activity_choice.answer` in the choice) |
| Package | choice |
| Goal | Say which option they want, or get a place in it |
| Type | Primary, real |
| Level | User goal |
| Requirement | RF-052 |
| Domain entities | Choice, option, answer |

## Context

The course asks something with a few answers: a day, a topic, a workshop with places.

## Preconditions

- The person may open the choice.

## Postconditions

- Success: the answer of the person is kept, with its place, and counts for their progress
- Failure: their answer is the one they had

## Main flow

| Step | Actor | System |
| --- | --- | --- |
| 1 | Opens the choice | Shows the question and its options, the places left when they are told, what the person chose, and the results or when they are shown (RN-255) |
| 2 | Marks an option, or several where it is allowed, and saves | Checks the dates and the places, keeps the answer in place of the one before (RN-253, RN-254) and shows the results if they are shown now |

## Alternative flows

| ID | Starts at step | Condition | Behaviour | Ends |
| --- | --- | --- | --- | --- |
| A1 | 2 | The option was filled meanwhile | Says so and shows the places as they are; the person keeps what they had | Continues at 2 |
| A2 | 1 | It is not open yet, or it closed | Shows the options without a way to choose, and says why | Without changes |
| A3 | 2 | The person takes the answer back | Deletes it, frees its place and undoes the progress (RN-258) | Continues at 1 |
| A4 | 1 | The answer may not change | Shows it without a way to change it | Without changes |

## Business rules

| ID | Rule |
| --- | --- |
| RN-253 | Choosing, changing and taking back |
| RN-254 | Places |
| RN-255 | When the results are seen |
| RN-258 | Progress |

## Specification

Behaviour source of truth: [specification.puml](./specification.puml)

![Specification](./specification.svg)

## Wireframes

![Wireframes](./wireframes.svg)

## Pending

| Question | Blocks |
| --- | --- |
| None | — |
