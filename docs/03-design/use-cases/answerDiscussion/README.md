---
id: UC-074
name: answerDiscussion
title: Answer in a discussion
status: accepted
origin: requirements
sourceOfTruth: model
---

# UC-074 Answer in a discussion — design realization

| Overview | Requirements | Analysis | Design | Implementation | Tests |
| --- | --- | --- | --- | --- | --- |
| [Use cases](../../../01-requirements/use-case-overview.svg) | [Requirements](../../../01-requirements/use-cases/answerDiscussion/README.md) | [Analysis](../../../02-analysis/use-cases/answerDiscussion/README.md) | **Design** | [Implementation](../../../04-implementation/use-cases/answerDiscussion/README.md) | [Tests](../../../04-implementation/use-cases/answerDiscussion/README.md#tests) |

Analysis: [README](../../../02-analysis/use-cases/answerDiscussion/README.md)

## Elements

| Design element | Kind | Code target |
| --- | --- | --- |
| Forum service | service | `crates/activity/plugins/forum/src/service/write.rs`, `crates/activity/plugins/forum/src/service/files.rs` |
| `POST /api/v1/activity_forum/discussions/{id}/messages`, and `PUT` and `DELETE /messages/{id}` | API endpoints | `crates/activity/plugins/forum/src/http/mod.rs` |

## Sequence

![Sequence](./sequence.svg)

## Data touched

| Table or entity | Operation |
| --- | --- |
| activity_forum.discussion | update |
| activity_forum.message, message_file | insert, update, delete |
| activity_forum.reading, participant | insert, update |
| progress.module_state | through the progress service |
