---
id: UC-061
name: resetActivity
title: Start an activity again
status: accepted
origin: requirements
sourceOfTruth: model
---

# UC-061 Start an activity again — design realization

| Overview | Requirements | Analysis | Design | Implementation | Tests |
| --- | --- | --- | --- | --- | --- |
| [Use cases](../../../01-requirements/use-case-overview.svg) | [Requirements](../../../01-requirements/use-cases/resetActivity/README.md) | [Analysis](../../../02-analysis/use-cases/resetActivity/README.md) | **Design** | [Implementation](../../../04-implementation/use-cases/resetActivity/README.md) | [Tests](../../../04-implementation/use-cases/resetActivity/README.md#tests) |

Analysis: [README](../../../02-analysis/use-cases/resetActivity/README.md)

## Elements

| Design element | Kind | Code target |
| --- | --- | --- |
| Course module service | service | `crates/activities/src/service/reset.rs` |
| `POST /api/v1/activities/course-modules/{id}/reset` | API endpoint | `crates/activities/src/http/mod.rs` |
| Life of the grades and of the progress | hooks | `crates/records/src/service/lifecycle.rs`, `crates/progress/src/service/lifecycle.rs` |

## Sequence

![Sequence](./sequence.svg)

## Data touched

| Table or entity | Operation |
| --- | --- |
| the tables of the type | delete what people did |
| records.grade | delete |
| progress.activity_state, signal, type_signal | delete |
| events.outbox | insert `activities.module_reset` |
