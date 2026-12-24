---
id: UC-050
name: managePlugin
title: Upgrade, disable or remove a plugin
actor: Campus administrator
package: plugins
status: accepted
origin: requirements
sourceOfTruth: model
requirement: RF-100
includes: 
extends: 
---

# UC-050 Upgrade, disable or remove a plugin

| Overview | Requirements | Analysis | Design | Implementation | Tests |
| --- | --- | --- | --- | --- | --- |
| [Use cases](../../../01-requirements/use-case-overview.svg) | **Requirements** | [Analysis](../../../02-analysis/use-cases/managePlugin/README.md) | [Design](../../../03-design/use-cases/managePlugin/README.md) | [Implementation](../../../04-implementation/use-cases/managePlugin/README.md) | [Tests](../../../04-implementation/use-cases/managePlugin/README.md#tests) |

## Use-case information

| Field | Value |
| --- | --- |
| Actor | Campus administrator (with `plugins.manage`) |
| Package | plugins |
| Goal | Keep extensions up to date, pause them or take them out without breaking the campus |
| Type | Primary, real |
| Level | User goal |
| Requirement | RF-100 |
| Domain entities | Plugin, Plugin version, Plugin failure |

## Context

Disabling keeps data; removing deletes it without running the plugin; an upgrade waits for a grant while the version before goes on.

## Preconditions

- The plugin is installed.

## Postconditions

- Success: the plugin is upgraded, disabled or removed, with its events published and an audit entry.
- Failure: the previous state is kept.

## Main flow

| Step | Actor | System |
| --- | --- | --- |
| 1 | Uploads a new version | Checks it as an install; it takes the place of the one before when what it asks for is granted (RN-205) |
| 2 | Disables the plugin | Stops its listeners, jobs, pages and widgets in every process; its deliveries wait (RN-209) |
| 3 | Removes it and writes its name to confirm | Deletes its tables at once and its files with the next cleaning; what referenced it shows as unavailable (RN-210) |

## Alternative flows

| ID | Starts at step | Condition | Behaviour | Ends |
| --- | --- | --- | --- | --- |
| A1 | — | The plugin keeps failing | It is disabled, and whoever manages plugins is told (RN-208) | Success |
| A2 | 1 | The tables of the new version cannot be made | The previous version stays installed and enabled (RN-207) | Failure |
| A3 | 1 or 3 | The last sign-in is not recent | The password is asked for, and it goes on (RN-032) | Success |

## Business rules

| ID | Rule |
| --- | --- |
| RN-032 | Recent sign-in |
| RN-205 | New capabilities wait |
| RN-207 | Migrations |
| RN-208 | Limits and automatic disabling |
| RN-209 | Disable keeps data |
| RN-210 | Removal |
| RN-211 | Compatible host interfaces |

## Specification

Behaviour source of truth: [specification.puml](./specification.puml)

![Specification](./specification.svg)

## Wireframes

![Wireframes](./wireframes.svg)

## Pending

| Question | Blocks |
| --- | --- |
| None | — |
