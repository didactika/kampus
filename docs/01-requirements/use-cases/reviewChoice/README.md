---
id: UC-068
name: reviewChoice
title: See who chose what
actor: Teacher
package: choice
status: accepted
origin: requirements
sourceOfTruth: model
requirement: RF-052
includes: 
extends: 
---

# UC-068 See who chose what

| Overview | Requirements | Analysis | Design | Implementation | Tests |
| --- | --- | --- | --- | --- | --- |
| [Use cases](../../../01-requirements/use-case-overview.svg) | **Requirements** | [Analysis](../../../02-analysis/use-cases/reviewChoice/README.md) | [Design](../../../03-design/use-cases/reviewChoice/README.md) | [Implementation](../../../04-implementation/use-cases/reviewChoice/README.md) | [Tests](../../../04-implementation/use-cases/reviewChoice/README.md#tests) |

## Use-case information

| Field | Value |
| --- | --- |
| Actor | Teacher (with `activity_choice.answers.view`, and `activity_choice.answers.manage` to choose for others) |
| Package | choice |
| Goal | Know what each person chose, and settle what is missing |
| Type | Primary, real |
| Level | User goal |
| Requirement | RF-052 |
| Domain entities | Option, answer |

## Context

The choice is closing: some have not answered, somebody asked for a change by mail, and the list has to be taken to the workshop.

## Preconditions

- The teacher may open the choice.

## Postconditions

- Success: the people have the answers the teacher gave them, or none
- Failure: nothing changes

## Main flow

| Step | Actor | System |
| --- | --- | --- |
| 1 | Opens the answers of the choice | Shows the people by name and in pages, with what each chose, when, and how many answered |
| 2 | Searches a name, or shows those who have not answered, those of an option or of a group | Shows those people |
| 3 | Marks some and chooses an option for them | Keeps it for all of them if there are places, whatever the dates (RN-257) |
| 4 | Exports the list | Gives a CSV with a person in each line |

## Alternative flows

| ID | Starts at step | Condition | Behaviour | Ends |
| --- | --- | --- | --- | --- |
| A1 | 3 | There are not places for all of them | Says so and changes nobody | Continues at 3 |
| A2 | 3 | The teacher takes away their answers | Asks, deletes them and frees their places | Continues at 2 |
| A3 | 1 | The groups are separate and the teacher belongs to some | Shows the people of those groups | Continues at 2 |

## Business rules

| ID | Rule |
| --- | --- |
| RN-256 | Who sees who chose what |
| RN-257 | Choosing for others |
| RN-254 | Places |

## Specification

Behaviour source of truth: [specification.puml](./specification.puml)

![Specification](./specification.svg)

## Wireframes

![Wireframes](./wireframes.svg)

## Pending

| Question | Blocks |
| --- | --- |
| None | — |
