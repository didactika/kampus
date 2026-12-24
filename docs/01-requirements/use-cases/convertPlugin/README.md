---
id: UC-066
name: convertPlugin
title: Convert a plugin of another platform
actor: Plugin developer
package: plugins
status: accepted
origin: requirements
sourceOfTruth: model
requirement: RF-101
includes: 
extends: 
---

# UC-066 Convert a plugin of another platform

| Overview | Requirements | Analysis | Design | Implementation | Tests |
| --- | --- | --- | --- | --- | --- |
| [Use cases](../../../01-requirements/use-case-overview.svg) | **Requirements** | [Analysis](../../../02-analysis/use-cases/convertPlugin/README.md) | [Design](../../../03-design/use-cases/convertPlugin/README.md) | [Implementation](../../../04-implementation/use-cases/convertPlugin/README.md) | [Tests](../../../04-implementation/use-cases/convertPlugin/README.md#tests) |

## Use-case information

| Field | Value |
| --- | --- |
| Actor | Plugin developer who has the package of the plugin |
| Package | plugins |
| Goal | Bring a plugin to Kampus and know what is left to do |
| Type | Primary, real |
| Level | User goal |
| Requirement | RF-101 |
| Domain entities | Plugin type, Capability, Plugin version |

## Context

A school that comes to Kampus has plugins of its own or of others, and each one has declarations, which are translated without doubt, and logic, which somebody has to understand. The converter is a program of the command line: `moodle2kampus`.

## Preconditions

- The developer has the package or the folder of the plugin and may change it under its licence.
- The developer has the repository of Kampus, where the converter is.

## Postconditions

- Success: a new folder has the plugin, its report and a package of work for each function that waits.
- Failure: nothing is written, and one sentence says why.

## Main flow

| Step | Actor | System |
| --- | --- | --- |
| 1 | Asks what the plugin is | Reads it without running anything of it and tells what it holds, what each thing it uses is in Kampus and how much is left to a person |
| 2 | Asks to convert it | Writes the tables, the permissions, the settings, the texts and the other declarations; writes the functions whose steps are certain; and leaves the others waiting, each with its package of work |
| 3 | Reads the report | Shows what is ready, what is lost and what is left, for who decides and for who develops |
| 4 | Finishes a function, alone or with an assistant | Tries the answer on a copy, keeps it only when the plugin builds and passes its tests, and takes the function out of what waits |

## Alternative flows

| ID | Starts at step | Condition | Behaviour | Ends |
| --- | --- | --- | --- | --- |
| A1 | 1 | What is given is not a plugin, is over the limits or has paths that leave the package | Says it in one sentence | Failure |
| A2 | 1 | The plugin carries other plugins inside | Leaves them out and notes that each one is converted on its own | Continues at 2 |
| A3 | 2 | The folder already has a conversion | Changes nothing and asks for another folder | Failure |
| A4 | 2 | The developer asks for a plugin that a campus installs | Writes its package, and tells what it may not have there | Continues at 3 |
| A5 | 4 | The answer does not build, does not pass or touches what is not its own | Keeps the function waiting, with what was wrong for the next attempt | Continues at 4 |

## Business rules

| ID | Rule |
| --- | --- |
| RN-204 | A converted plugin declares every capability it uses, and none that it does not |

## Specification

Behaviour source of truth: [specification.puml](./specification.puml)

![Specification](./specification.svg)

## Wireframes

![Wireframes](./wireframes.svg)

## Pending

| Question | Blocks |
| --- | --- |
| None | — |
