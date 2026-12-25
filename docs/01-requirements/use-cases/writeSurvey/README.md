---
id: UC-070
name: writeSurvey
title: Write the questions of a survey
actor: Teacher
package: survey
status: accepted
origin: requirements
sourceOfTruth: model
requirement: RF-052
includes: 
extends: 
---

# UC-070 Write the questions of a survey

| Overview | Requirements | Analysis | Design | Implementation | Tests |
| --- | --- | --- | --- | --- | --- |
| [Use cases](../../../01-requirements/use-case-overview.svg) | **Requirements** | [Analysis](../../../02-analysis/use-cases/writeSurvey/README.md) | [Design](../../../03-design/use-cases/writeSurvey/README.md) | [Implementation](../../../04-implementation/use-cases/writeSurvey/README.md) | [Tests](../../../04-implementation/use-cases/writeSurvey/README.md#tests) |

## Use-case information

| Field | Value |
| --- | --- |
| Actor | Teacher (with `activity_survey.questions.manage`, and `activity_survey.templates.manage` to keep templates) |
| Package | survey |
| Goal | Ask what they want to know, to those it concerns |
| Type | Primary, real |
| Level | User goal |
| Requirement | RF-052 |
| Domain entities | Question, template |

## Context

The teacher asks the same at the end of each unit, with a question more this time.

## Preconditions

- The survey is an activity of a course.

## Postconditions

- Success: the survey has the questions as they were written
- Failure: the questions are the ones there were

## Main flow

| Step | Actor | System |
| --- | --- | --- |
| 1 | Opens the questions of the survey | Shows them in their order, each with its kind |
| 2 | Adds some, one by one, from a template or from a file, and writes, moves, copies or deletes them | Shows them as they will be, and that they are not saved yet |
| 3 | Makes a question depend on an answer before it | Offers the options of the questions before it (RN-260) |
| 4 | Saves | Checks them all and keeps them together, from the version they were read with (RN-259) |

## Alternative flows

| ID | Starts at step | Condition | Behaviour | Ends |
| --- | --- | --- | --- | --- |
| A1 | 4 | A question is not complete | Opens it and says what is missing | Continues at 2 |
| A2 | 4 | Somebody else saved meanwhile | Says so and undoes nothing of theirs | Continues at 1 |
| A3 | 4 | A question with answers was deleted, or one of its options | Says so and changes nothing (RN-261) | Continues at 2 |
| A4 | 1 | The teacher keeps the questions as a template | Asks for a name and where, and keeps them without their files (RN-270) | Continues at 1 |

## Business rules

| ID | Rule |
| --- | --- |
| RN-259 | Questions, all together |
| RN-260 | What depends on an answer |
| RN-261 | Once somebody answered |
| RN-270 | Templates |

## Specification

Behaviour source of truth: [specification.puml](./specification.puml)

![Specification](./specification.svg)

## Wireframes

![Wireframes](./wireframes.svg)

## Pending

| Question | Blocks |
| --- | --- |
| None | — |
