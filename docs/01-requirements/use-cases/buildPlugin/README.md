---
id: UC-051
name: buildPlugin
title: Build and package a plugin
actor: Plugin developer
package: plugins
status: accepted
origin: requirements
sourceOfTruth: model
requirement: RF-102
includes: 
extends: 
---

# UC-051 Build and package a plugin

| Overview | Requirements | Analysis | Design | Implementation | Tests |
| --- | --- | --- | --- | --- | --- |
| [Use cases](../../../01-requirements/use-case-overview.svg) | **Requirements** | [Analysis](../../../02-analysis/use-cases/buildPlugin/README.md) | [Design](../../../03-design/use-cases/buildPlugin/README.md) | [Implementation](../../../04-implementation/use-cases/buildPlugin/README.md) | [Tests](../../../04-implementation/use-cases/buildPlugin/README.md#tests) |

## Use-case information

| Field | Value |
| --- | --- |
| Actor | Plugin developer with the SDK |
| Package | plugins |
| Goal | Write a plugin of a type, test it against the host and publish a signed package |
| Type | Primary, real |
| Level | User goal |
| Requirement | RF-102 |
| Domain entities | Plugin type, Capability, Plugin version |

## Context

The SDK wraps the WIT worlds; a host test harness runs the plugin with an in-memory database.

## Preconditions

- The developer has the SDK and a signing key.

## Postconditions

- Success: a signed package with its manifest is ready to install.
- Failure: the harness reports the failing contracts.

## Main flow

| Step | Actor | System |
| --- | --- | --- |
| 1 | Scaffolds a plugin of a type | `kampus plugin new` writes a plugin that works, with its manifest, texts and tests |
| 2 | Implements and tests it | `kampus plugin test` runs its package in the harness with limits (RN-208) |
| 3 | Packs it | `kampus plugin pack` builds the component, computes the digest and signs it (RN-203) |

## Alternative flows

| ID | Starts at step | Condition | Behaviour | Ends |
| --- | --- | --- | --- | --- |
| A1 | 2 | The plugin uses an interface it did not declare | The harness does not load it and names what is missing, as a campus (RN-204) | Failure |
| A2 | 3 | A campus would refuse the package | It is not written, and everything wrong with it is told | Failure |
| A3 | 3 | There is no key | The package is not signed; only a campus for tests takes it (RN-203) | Success |

## Business rules

| ID | Rule |
| --- | --- |
| RN-203 | Signed packages |
| RN-204 | Declared calls only |
| RN-208 | Limits |
| RN-211 | SDK compatibility |

## Specification

Behaviour source of truth: [specification.puml](./specification.puml)

![Specification](./specification.svg)

## Wireframes

![Wireframes](./wireframes.svg)

## Pending

| Question | Blocks |
| --- | --- |
| None | — |
