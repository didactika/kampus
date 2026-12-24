---
id: UC-062
name: manageFolder
title: Keep the files of a folder
actor: Teacher
package: materials
status: accepted
origin: requirements
sourceOfTruth: model
requirement: RF-052
includes: 
extends: 
---

# UC-062 Keep the files of a folder

| Overview | Requirements | Analysis | Design | Implementation | Tests |
| --- | --- | --- | --- | --- | --- |
| [Use cases](../../../01-requirements/use-case-overview.svg) | **Requirements** | [Analysis](../../../02-analysis/use-cases/manageFolder/README.md) | [Design](../../../03-design/use-cases/manageFolder/README.md) | [Implementation](../../../04-implementation/use-cases/manageFolder/README.md) | [Tests](../../../04-implementation/use-cases/manageFolder/README.md#tests) |

## Use-case information

| Field | Value |
| --- | --- |
| Actor | Teacher (with `activity_folder.files.manage` in the folder) |
| Package | materials |
| Goal | Give the course many files in order, without an activity for each |
| Type | Primary, real |
| Level | User goal |
| Requirement | RF-052 |
| Domain entities | Folder, folder entry, file |

## Context

A course has files that go together: the readings of a unit, the sheets of a workshop. They are kept where they are read, in the page of the folder.

## Preconditions

- The folder is in its course and the teacher may open it.

## Postconditions

- Success: the folder has the files and folders the teacher left, each with a name any system keeps
- Failure: nothing changes

## Main flow

| Step | Actor | System |
| --- | --- | --- |
| 1 | Opens the folder | Shows its tree with what may be done with each file and folder |
| 2 | Adds one or several files to a folder, or makes a folder | Uploads each file, keeps it with its name, numbered when the name is taken (RN-246), and shows it in its place |
| 3 | Renames, moves or deletes a file or a folder | Changes it with everything inside, in one transaction (RN-247) |

## Alternative flows

| ID | Starts at step | Condition | Behaviour | Ends |
| --- | --- | --- | --- | --- |
| A1 | 2 | A file is too large, or does not fit in the space of the course | Says which one and why, and keeps the others | Continues at 2 |
| A2 | 3 | Something else has that name there | Refuses it and says so | Continues at 3 |
| A3 | 3 | A folder would go inside itself | Refuses it | Continues at 3 |
| A4 | 2 | The folder already holds 2,000 files and folders | Refuses it and says so | Without changes |

## Business rules

| ID | Rule |
| --- | --- |
| RN-245 | What a folder holds |
| RN-246 | Names and paths |
| RN-247 | Changes of a folder |

## Specification

Behaviour source of truth: [specification.puml](./specification.puml)

![Specification](./specification.svg)

## Wireframes

![Wireframes](./wireframes.svg)

## Pending

| Question | Blocks |
| --- | --- |
| None | — |
