---
id: UC-051
name: buildPlugin
title: Build and package a plugin
status: accepted
origin: requirements
sourceOfTruth: model
---

# UC-051 Build and package a plugin — design realization

| Overview | Requirements | Analysis | Design | Implementation | Tests |
| --- | --- | --- | --- | --- | --- |
| [Use cases](../../../01-requirements/use-case-overview.svg) | [Requirements](../../../01-requirements/use-cases/buildPlugin/README.md) | [Analysis](../../../02-analysis/use-cases/buildPlugin/README.md) | **Design** | [Implementation](../../../04-implementation/use-cases/buildPlugin/README.md) | [Tests](../../../04-implementation/use-cases/buildPlugin/README.md#tests) |

Analysis: [README](../../../02-analysis/use-cases/buildPlugin/README.md)

## Elements

| Design element | Kind | Code target |
| --- | --- | --- |
| What a plugin is written with | library | `crates/sdk` |
| Building, testing and packing | library | `crates/sdk-tools`, on `crates/plugin-host/src/harness/mod.rs` |
| `kampus plugin` commands | tool | `tools/kampus` |
| What a new plugin starts from | samples | `samples/plugins` |
| WIT packages | contract | `crates/plugin-host/wit/kampus.wit` |

## Sequence

![Sequence](./sequence.svg)

## Data touched

| Table or entity | Operation |
| --- | --- |
| none (local build) | — |
