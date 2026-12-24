---
id: UC-051
name: buildPlugin
title: Build and package a plugin
status: accepted
origin: requirements
sourceOfTruth: model
---

# UC-051 Build and package a plugin — implementation

| Overview | Requirements | Analysis | Design | Implementation | Tests |
| --- | --- | --- | --- | --- | --- |
| [Use cases](../../../01-requirements/use-case-overview.svg) | [Requirements](../../../01-requirements/use-cases/buildPlugin/README.md) | [Analysis](../../../02-analysis/use-cases/buildPlugin/README.md) | [Design](../../../03-design/use-cases/buildPlugin/README.md) | **Implementation** | [Tests](../../../04-implementation/use-cases/buildPlugin/README.md#tests) |

Design: [README](../../../03-design/use-cases/buildPlugin/README.md)

## Code

| Element | Kind | Location | Verified |
| --- | --- | --- | --- |
| SDK and test harness | tool | `crates/sdk`, `crates/plugin-host/src/harness/mod.rs` | no (to build) |
| WIT packages | contract | `crates/plugin-host/wit/kampus.wit` | yes |

## Tests

| Test | Covers | Location | Result |
| --- | --- | --- | --- |
| A component that misbehaves ends alone, and what it asks for is checked | RN-204, RN-206, RN-208 | `crates/plugin-host/tests/integration/isolation.rs` | pass |
| The manifest, the capabilities, the tables and the requests | RN-204, RN-206 | `crates/plugin-host/tests/unit/` | pass |
| The harness answers as the database does | RN-206 | `crates/plugin-host/tests/integration/storage.rs` | pass |
| Building, packing and testing a plugin | RN-203 to RN-211 | `crates/sdk` | planned |
