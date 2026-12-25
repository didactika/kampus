---
id: UC-075
name: keepForumInOrder
title: Keep a forum in order
status: accepted
origin: requirements
sourceOfTruth: model
---

# UC-075 Keep a forum in order — design realization

| Overview | Requirements | Analysis | Design | Implementation | Tests |
| --- | --- | --- | --- | --- | --- |
| [Use cases](../../../01-requirements/use-case-overview.svg) | [Requirements](../../../01-requirements/use-cases/keepForumInOrder/README.md) | [Analysis](../../../02-analysis/use-cases/keepForumInOrder/README.md) | **Design** | [Implementation](../../../04-implementation/use-cases/keepForumInOrder/README.md) | [Tests](../../../04-implementation/use-cases/keepForumInOrder/README.md#tests) |

Analysis: [README](../../../02-analysis/use-cases/keepForumInOrder/README.md)

## Elements

| Design element | Kind | Code target |
| --- | --- | --- |
| Forum service | service | `crates/activity/plugins/forum/src/service/manage.rs` |
| `PATCH /api/v1/activity_forum/discussions/{id}` and `DELETE /messages/{id}` | API endpoints | `crates/activity/plugins/forum/src/http/mod.rs` |

## Sequence

![Sequence](./sequence.svg)

## Data touched

| Table or entity | Operation |
| --- | --- |
| activity_forum.discussion | update, delete |
| activity_forum.message, message_file | update, delete |
| activity_forum.participant | update |
| progress.module_state | through the progress service |
