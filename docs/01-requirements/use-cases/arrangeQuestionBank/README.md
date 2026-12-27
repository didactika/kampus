---
id: UC-121
name: arrangeQuestionBank
title: Keep a question bank in order
actor: Teacher, Manager
package: questions
status: accepted
origin: requirements
sourceOfTruth: model
requirement: RF-088
includes: 
extends: 
---

# UC-121 Keep a question bank in order

| Overview | Requirements | Analysis | Design | Implementation | Tests |
| --- | --- | --- | --- | --- | --- |
| [Use cases](../../../01-requirements/use-case-overview.svg) | **Requirements** | [Analysis](../../../02-analysis/use-cases/arrangeQuestionBank/README.md) | [Design](../../../03-design/use-cases/arrangeQuestionBank/README.md) | [Implementation](../../../04-implementation/use-cases/arrangeQuestionBank/README.md) | [Tests](../../../04-implementation/use-cases/arrangeQuestionBank/README.md#tests) |

## Use-case information

| Field | Value |
| --- | --- |
| Actor | Teacher (in the bank of their courses), Manager (in that of a category) |
| Package | questions |
| Goal | Find a question among hundreds, and take it to another course |
| Type | Primary, real |
| Level | User goal |
| Requirement | RF-088 |
| Domain entities | Question folder, Question |

## Context

The bank of a course has grown for years. Somebody wants the questions of each unit together, those that are no longer good out of the way without spoiling the quizzes that asked them, and some of them in the bank of the department for other courses to use.

## Preconditions

- The person holds `questions.view` in the course or in the category, and `questions.manage` to change anything

## Postconditions

- Success: the questions are where the person wants them, and what asks them goes on as it was
- Failure: nothing changes, and the reason is told

## Main flow

| Step | Actor | System |
| --- | --- | --- |
| 1 | Opens the question bank | Shows its folders, its tags and its questions, those last changed first, and the banks of the categories above (RN-360) |
| 2 | Looks for some words, a type, a tag or how questions stand | Shows a page of those that fit |
| 3 | Chooses some and puts them in a folder | Moves them |
| 4 | Copies some to another bank | Copies their last version there, with their files and their tags (RN-369) |

## Alternative flows

| ID | Starts at step | Condition | Behaviour | Ends |
| --- | --- | --- | --- | --- |
| A1 | 1 | The bank is of a category where the person does not write | Offers to read it and to copy from it, and nothing else (RN-360) | Continues at 2 |
| A2 | 3 | The person retires them | Leaves them where they are and in what asks them, and offers them to nothing new (RN-366) | Ends |
| A3 | 3 | The person deletes them and an activity asks some | Deletes the others and says which stay (RN-367) | Continues at 2 |
| A4 | 1 | The person deletes a folder with questions | Leaves them in the one it was in (RN-368) | Continues at 1 |

## Business rules

| ID | Rule |
| --- | --- |
| RN-360 | Who reads and who writes in each bank |
| RN-366 | Questions that are retired |
| RN-367 | Questions that are not deleted |
| RN-368 | Folders |
| RN-369 | Copies |

## Specification

Behaviour source of truth: [specification.puml](./specification.puml)

![Specification](./specification.svg)

## Wireframes

![Wireframes](./wireframes.svg)

## Pending

| Question | Blocks |
| --- | --- |
| None | — |
