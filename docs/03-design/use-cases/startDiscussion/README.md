---
id: UC-073
name: startDiscussion
title: Start a discussion
status: accepted
origin: requirements
sourceOfTruth: model
---

# UC-073 Start a discussion — design realization

| Overview | Requirements | Analysis | Design | Implementation | Tests |
| --- | --- | --- | --- | --- | --- |
| [Use cases](../../../01-requirements/use-case-overview.svg) | [Requirements](../../../01-requirements/use-cases/startDiscussion/README.md) | [Analysis](../../../02-analysis/use-cases/startDiscussion/README.md) | **Design** | [Implementation](../../../04-implementation/use-cases/startDiscussion/README.md) | [Tests](../../../04-implementation/use-cases/startDiscussion/README.md#tests) |

Analysis: [README](../../../02-analysis/use-cases/startDiscussion/README.md)

## Elements

| Design element | Kind | Code target |
| --- | --- | --- |
| Forum service | service | `crates/activity/plugins/forum/src/service/write.rs`, `crates/activity/plugins/forum/src/service/here.rs`, `crates/activity/plugins/forum/src/service/rules.rs` |
| `POST /api/v1/activity_forum/forums/{id}/discussions` | API endpoint | `crates/activity/plugins/forum/src/http/mod.rs` |

## Sequence

![Sequence](./sequence.svg)

## Data touched

| Table or entity | Operation |
| --- | --- |
| activity_forum.discussion, message, message_file, reading, participant | insert |
| files.file | through the files service |
| progress.module_state | through the progress service |
