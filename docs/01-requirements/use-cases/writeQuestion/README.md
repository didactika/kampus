---
id: UC-120
name: writeQuestion
title: Write a question
actor: Teacher, Manager
package: questions
status: accepted
origin: requirements
sourceOfTruth: model
requirement: RF-088
includes: 
extends: 
---

# UC-120 Write a question

| Overview | Requirements | Analysis | Design | Implementation | Tests |
| --- | --- | --- | --- | --- | --- |
| [Use cases](../../../01-requirements/use-case-overview.svg) | **Requirements** | [Analysis](../../../02-analysis/use-cases/writeQuestion/README.md) | [Design](../../../03-design/use-cases/writeQuestion/README.md) | [Implementation](../../../04-implementation/use-cases/writeQuestion/README.md) | [Tests](../../../04-implementation/use-cases/writeQuestion/README.md#tests) |

## Use-case information

| Field | Value |
| --- | --- |
| Actor | Teacher (in the bank of their courses), Manager (in that of a category) |
| Package | questions |
| Goal | Have a question ready to be asked, sure that it is graded as intended |
| Type | Primary, real |
| Level | User goal |
| Requirement | RF-088 |
| Domain entities | Question, Question version, Question type, Question text |

## Context

Somebody prepares a course and writes a question with a picture and four options. They want to see it as the people of the course will, and to be able to correct it in a year without spoiling what was answered.

## Preconditions

- The person holds `questions.manage` in the course or in the category

## Postconditions

- Success: the question has a version, a draft or one that is ready to be asked
- Failure: nothing is kept, and each thing to change is told beside its field

## Main flow

| Step | Actor | System |
| --- | --- | --- |
| 1 | Opens the question bank of the course and chooses to write a question of a type | Asks for what every question has and for what that type keeps |
| 2 | Writes the text, what there is to answer and which answer is right | Shows the question as whoever answers will see it (RN-370) |
| 3 | Answers it to try it | Grades that answer and tells what it would tell, and keeps nothing |
| 4 | Keeps it, as a draft or ready | Checks it, sanitises its texts, takes in its files and keeps the version (RN-361, RN-362) |

## Alternative flows

| ID | Starts at step | Condition | Behaviour | Ends |
| --- | --- | --- | --- | --- |
| A1 | 4 | Something is missing or wrong, such as no option with the whole mark | Says what, beside each field, and keeps nothing (RN-362) | Continues at 2 |
| A2 | 1 | The question is there and is ready | Keeps the change as another version; the one before stays for whoever was asked it (RN-361) | Ends |
| A3 | 4 | Somebody else changed the question meanwhile | Says so and overwrites nothing (RN-361) | Continues at 1 |
| A4 | 4 | A text names a file of a question of a bank the person does not read | Refuses it and says which text (RN-365) | Continues at 2 |

## Business rules

| ID | Rule |
| --- | --- |
| RN-360 | Who writes in each bank |
| RN-361 | Drafts, versions that are ready and two people at once |
| RN-362 | What a type checks |
| RN-363 | What whoever answers receives |
| RN-365 | The files of a text |
| RN-370 | A question is tried without keeping anything |

## Specification

Behaviour source of truth: [specification.puml](./specification.puml)

![Specification](./specification.svg)

## Wireframes

![Wireframes](./wireframes.svg)

## Pending

| Question | Blocks |
| --- | --- |
| None | — |
