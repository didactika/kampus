---
id: UC-066
name: convertPlugin
title: Convert a plugin of another platform
status: accepted
origin: requirements
sourceOfTruth: model
---

# UC-066 Convert a plugin of another platform — design realization

| Overview | Requirements | Analysis | Design | Implementation | Tests |
| --- | --- | --- | --- | --- | --- |
| [Use cases](../../../01-requirements/use-case-overview.svg) | [Requirements](../../../01-requirements/use-cases/convertPlugin/README.md) | [Analysis](../../../02-analysis/use-cases/convertPlugin/README.md) | **Design** | [Implementation](../../../04-implementation/use-cases/convertPlugin/README.md) | [Tests](../../../04-implementation/use-cases/convertPlugin/README.md#tests) |

Analysis: [README](../../../02-analysis/use-cases/convertPlugin/README.md)

## Elements

The whole design is in [moodle2kampus](../../moodle2kampus/README.md).

| Design element | Kind | Code target |
| --- | --- | --- |
| `moodle2kampus analyse`, `convert`, `finish` | commands | `tools/moodle2kampus/src/main.rs` |
| Source and PHP | reader | `tools/moodle2kampus/src/source`, `src/php` |
| Analysis and equivalences | service | `tools/moodle2kampus/src/analysis`, `src/equivalence` |
| Translators and logic | service | `tools/moodle2kampus/src/translate`, `src/logic` |
| Writers and report | service | `tools/moodle2kampus/src/write`, `src/report` |
| Work | service | `tools/moodle2kampus/src/work` |

## Sequence

![Sequence](./sequence.svg)

## Data touched

| Table or entity | Operation |
| --- | --- |
| none (files of the developer) | — |
