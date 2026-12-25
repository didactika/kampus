---
id: UC-071
name: reviewSurvey
title: Read the results of a survey
actor: Teacher
package: survey
status: accepted
origin: requirements
sourceOfTruth: model
requirement: RF-052
includes: 
extends: 
---

# UC-071 Read the results of a survey

| Overview | Requirements | Analysis | Design | Implementation | Tests |
| --- | --- | --- | --- | --- | --- |
| [Use cases](../../../01-requirements/use-case-overview.svg) | **Requirements** | [Analysis](../../../02-analysis/use-cases/reviewSurvey/README.md) | [Design](../../../03-design/use-cases/reviewSurvey/README.md) | [Implementation](../../../04-implementation/use-cases/reviewSurvey/README.md) | [Tests](../../../04-implementation/use-cases/reviewSurvey/README.md#tests) |

## Use-case information

| Field | Value |
| --- | --- |
| Actor | Teacher (with `activity_survey.responses.view`, and `activity_survey.responses.manage` to remind and to delete) |
| Package | survey |
| Goal | Know what the people said, and get those who are missing to say it |
| Type | Primary, real |
| Level | User goal |
| Requirement | RF-052 |
| Domain entities | Response, answer, participation |

## Context

The survey closes on Friday and half of the course has not answered.

## Preconditions

- The teacher may open the survey.

## Postconditions

- Success: the teacher has the results, and who was missing was reminded
- Failure: nothing changes

## Main flow

| Step | Actor | System |
| --- | --- | --- |
| 1 | Opens the results | Shows how many answered and, for each question, how many chose each option, or its mean and how the numbers spread, or the texts (RN-266) |
| 2 | Chooses a group, in a survey with names | Shows the results of its people |
| 3 | Opens the responses | Shows them one by one, and in a survey with names the people with whether each answered |
| 4 | Sends a reminder | Notifies those who have not answered (RN-269) |
| 5 | Exports the responses | Gives a CSV with a response in each line |

## Alternative flows

| ID | Starts at step | Condition | Behaviour | Ends |
| --- | --- | --- | --- | --- |
| A1 | 1 | It is anonymous and fewer than three people answered | Says so and shows only how many (RN-267) | Continues at 4 |
| A2 | 4 | A reminder was sent that day | Offers none and says when the last one was | Without changes |
| A3 | 3 | The teacher deletes a response | Asks, says whether its person may answer again, and deletes it (RN-269) | Continues at 3 |
| A4 | 1, 3 | It is anonymous and new responses wait for others | Says how many, and that they come in by groups of three so that nobody is recognised (RN-267) | Continues |

## Business rules

| ID | Rule |
| --- | --- |
| RN-266 | What the answers add up to |
| RN-267 | Few answers without names |
| RN-268 | What learners see |
| RN-269 | Reminding and deleting |

## Specification

Behaviour source of truth: [specification.puml](./specification.puml)

![Specification](./specification.svg)

## Wireframes

![Wireframes](./wireframes.svg)

## Pending

| Question | Blocks |
| --- | --- |
| None | — |
