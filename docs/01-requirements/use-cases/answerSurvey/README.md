---
id: UC-069
name: answerSurvey
title: Answer a survey
actor: Student
package: survey
status: accepted
origin: requirements
sourceOfTruth: model
requirement: RF-052
includes: 
extends: 
---

# UC-069 Answer a survey

| Overview | Requirements | Analysis | Design | Implementation | Tests |
| --- | --- | --- | --- | --- | --- |
| [Use cases](../../../01-requirements/use-case-overview.svg) | **Requirements** | [Analysis](../../../02-analysis/use-cases/answerSurvey/README.md) | [Design](../../../03-design/use-cases/answerSurvey/README.md) | [Implementation](../../../04-implementation/use-cases/answerSurvey/README.md) | [Tests](../../../04-implementation/use-cases/answerSurvey/README.md#tests) |

## Use-case information

| Field | Value |
| --- | --- |
| Actor | Student (with `activity_survey.answer` in the survey) |
| Package | survey |
| Goal | Say what they think, knowing who will read it |
| Type | Primary, real |
| Level | User goal |
| Requirement | RF-052 |
| Domain entities | Survey, question, draft, response, answer, participation |

## Context

The course asks something at the end of a unit. Some of it only makes sense to some of them, and it may take a while.

## Preconditions

- The person may open the survey.

## Postconditions

- Success: the answers are kept, with the name of the person or without it, and count for their progress
- Failure: what the person wrote is kept as a draft of theirs

## Main flow

| Step | Actor | System |
| --- | --- | --- |
| 1 | Opens the survey | Says whether it is anonymous (RN-262) and shows the first step, with what the person had written (RN-264) |
| 2 | Answers and goes on | Shows the questions that follow from what was answered (RN-260), and keeps what is written |
| 3 | Sends the answers | Checks the dates and each answer, keeps the ones that were asked (RN-260, RN-263), deletes the draft and thanks the person |

## Alternative flows

| ID | Starts at step | Condition | Behaviour | Ends |
| --- | --- | --- | --- | --- |
| A1 | 3 | An answer is missing or is not right | Shows its step and says what is wrong beside it | Continues at 2 |
| A2 | 1 | It is not open yet, or it closed | Says so | Without changes |
| A3 | 1 | The person answered before | Says when, and offers to change the answers or to answer again where it is allowed (RN-263) | Continues at 2 |
| A4 | 3 | The results are shown to whoever answered | Offers them, once three people have answered (RN-268) | Without changes |

## Business rules

| ID | Rule |
| --- | --- |
| RN-260 | What is asked |
| RN-262 | Without names |
| RN-263 | Who answers, when and how many times |
| RN-264 | Draft |
| RN-265 | Progress |

## Specification

Behaviour source of truth: [specification.puml](./specification.puml)

![Specification](./specification.svg)

## Wireframes

![Wireframes](./wireframes.svg)

## Pending

| Question | Blocks |
| --- | --- |
| None | — |
