---
id: UC-105
name: seeWhatIsLeft
title: See what is left to do
actor: Student
package: progress
status: accepted
origin: requirements
sourceOfTruth: model
requirement: RF-087
includes: 
extends: 
---

# UC-105 See what is left to do

| Overview | Requirements | Analysis | Design | Implementation | Tests |
| --- | --- | --- | --- | --- | --- |
| [Use cases](../../../01-requirements/use-case-overview.svg) | **Requirements** | [Analysis](../../../02-analysis/use-cases/seeWhatIsLeft/README.md) | [Design](../../../03-design/use-cases/seeWhatIsLeft/README.md) | [Implementation](../../../04-implementation/use-cases/seeWhatIsLeft/README.md) | [Tests](../../../04-implementation/use-cases/seeWhatIsLeft/README.md#tests) |

## Use-case information

| Field | Value |
| --- | --- |
| Actor | Student |
| Package | progress |
| Goal | Go on with the next thing without looking for it in every course |
| Type | Primary, real |
| Level | User goal |
| Requirement | RF-087 |
| Domain entities | Progress rule, Activity progress, Participation |

## Context

A student takes six courses. On Monday they want to know what waits for them, what is due first, and go straight to it.

## Preconditions

- The home or the page of the course shows the widget Left to do

## Postconditions

- Success: the person reads the activities they have not done yet, those due first, and opens one from there
- Failure: the page is shown without the widget

## Main flow

| Step | Actor | System |
| --- | --- | --- |
| 1 | Opens their home | Lists what is left to do in the courses they have in progress: the activities that ask for something, that they may open now and have not done, those due first (RN-338) |
| 2 | Presses one | Opens the activity |
| 3 | Does what it asks for | Takes it off the list |

## Alternative flows

| ID | Starts at step | Condition | Behaviour | Ends |
| --- | --- | --- | --- | --- |
| A1 | 1 | The page is that of a course | Lists what is left in that course only | Continues at 2 |
| A2 | 1 | Something was due and is still accepted | Keeps it in its place and marks it as late | Continues at 2 |
| A3 | 1 | Nothing is left | Says so | Ends |

## Business rules

| ID | Rule |
| --- | --- |
| RN-338 | What is left to do, and in what order |
| RN-123 | Whom progress is followed for |

## Specification

Behaviour source of truth: [specification.puml](./specification.puml)

![Specification](./specification.svg)

## Wireframes

![Wireframes](./wireframes.svg)

## Pending

| Question | Blocks |
| --- | --- |
| None | — |
