---
id: UC-063
name: readFolder
title: Read a folder, or take it whole
actor: Student
package: materials
status: accepted
origin: requirements
sourceOfTruth: model
requirement: RF-052
includes: 
extends: 
---

# UC-063 Read a folder, or take it whole

| Overview | Requirements | Analysis | Design | Implementation | Tests |
| --- | --- | --- | --- | --- | --- |
| [Use cases](../../../01-requirements/use-case-overview.svg) | **Requirements** | [Analysis](../../../02-analysis/use-cases/readFolder/README.md) | [Design](../../../03-design/use-cases/readFolder/README.md) | [Implementation](../../../04-implementation/use-cases/readFolder/README.md) | [Tests](../../../04-implementation/use-cases/readFolder/README.md#tests) |

## Use-case information

| Field | Value |
| --- | --- |
| Actor | Student (anybody who may open the folder) |
| Package | materials |
| Goal | Open one file, or have them all at once |
| Type | Primary, real |
| Level | User goal |
| Requirement | RF-052 |
| Domain entities | Folder, folder entry, file |

## Context

Somebody studies with the files of a unit, one now and another later, or takes all of them before a journey.

## Preconditions

- The person may open the folder.

## Postconditions

- Success: the person has the file, or a ZIP with every file in its folder
- Failure: nothing changes

## Main flow

| Step | Actor | System |
| --- | --- | --- |
| 1 | Opens the folder | Shows its tree, open or closed as the teacher chose, with the type and size of each file |
| 2 | Presses a file | Checks again that they may read it and opens it with a link that ends in minutes |
| 3 | Presses to download everything | Sends one ZIP with the files in their folders, written as it is sent (RN-248) |

## Alternative flows

| ID | Starts at step | Condition | Behaviour | Ends |
| --- | --- | --- | --- | --- |
| A1 | 1 | The folder weighs more than the campus sends at once | Does not offer it whole and says why; its files are opened one by one | Continues at 2 |
| A2 | 1 | The folder is empty | Says so | Without changes |

## Business rules

| ID | Rule |
| --- | --- |
| RN-245 | What a folder holds |
| RN-248 | The whole folder in one file |
| RN-128 | Who reads a file |

## Specification

Behaviour source of truth: [specification.puml](./specification.puml)

![Specification](./specification.svg)

## Wireframes

![Wireframes](./wireframes.svg)

## Pending

| Question | Blocks |
| --- | --- |
| None | — |
