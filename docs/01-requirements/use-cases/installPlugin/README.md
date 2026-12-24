---
id: UC-049
name: installPlugin
title: Install a plugin
actor: Campus administrator
package: plugins
status: accepted
origin: requirements
sourceOfTruth: model
requirement: RF-100
includes: 
extends: 
---

# UC-049 Install a plugin

| Overview | Requirements | Analysis | Design | Implementation | Tests |
| --- | --- | --- | --- | --- | --- |
| [Use cases](../../../01-requirements/use-case-overview.svg) | **Requirements** | [Analysis](../../../02-analysis/use-cases/installPlugin/README.md) | [Design](../../../03-design/use-cases/installPlugin/README.md) | [Implementation](../../../04-implementation/use-cases/installPlugin/README.md) | [Tests](../../../04-implementation/use-cases/installPlugin/README.md#tests) |

## Use-case information

| Field | Value |
| --- | --- |
| Actor | Campus administrator (with `plugins.manage`) |
| Package | plugins |
| Goal | Add an extension to the campus, knowing exactly what it may do |
| Type | Primary, real |
| Level | User goal |
| Requirement | RF-100 |
| Domain entities | Plugin, Plugin version, Capability grant, Publisher |

## Context

Plugins are signed WebAssembly packages with a manifest; they run only after their capabilities are granted.

## Preconditions

- The actor holds `plugins.manage`.

## Postconditions

- Success: the plugin is installed and runs, with its contributions live in every process of the campus; `plugins.installed` is published.
- Failure: nothing is installed; the reason is shown.

## Main flow

| Step | Actor | System |
| --- | --- | --- |
| 1 | Uploads a package | Checks its signature, its manifest and its component, and shows what it asks for with the risk of each thing (RN-203, RN-204) |
| 2 | Grants what it asks for | Makes its tables and keeps the grants together (RN-205, RN-207); its listeners, jobs, pages and widgets work from then on |

## Alternative flows

| ID | Starts at step | Condition | Behaviour | Ends |
| --- | --- | --- | --- | --- |
| A1 | 1 | Not signed by a trusted publisher, or something wrong with it | `422` with the reason; nothing is kept | Failure |
| A2 | 1 | The name of another plugin, or a plugin of another publisher | `409`; nothing is kept | Failure |
| A3 | 2 | The actor does not want to grant it | Turns it down; it is forgotten | Failure |
| A4 | 2 | Its tables cannot be made | `409`; nothing of them is left, and it waits | Failure |
| A5 | 2 | The last sign-in is not recent | The password is asked for, and the grant goes on (RN-032) | Success |

## Business rules

| ID | Rule |
| --- | --- |
| RN-032 | Recent sign-in |
| RN-203 | Verified packages |
| RN-204 | Declarative manifest |
| RN-205 | Granted capabilities |
| RN-206 | Own tables only |
| RN-207 | Migrations |

## Specification

Behaviour source of truth: [specification.puml](./specification.puml)

![Specification](./specification.svg)

## Wireframes

![Wireframes](./wireframes.svg)

## Pending

| Question | Blocks |
| --- | --- |
| None | — |
