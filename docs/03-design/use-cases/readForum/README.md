---
id: UC-072
name: readForum
title: Read a forum
status: accepted
origin: requirements
sourceOfTruth: model
---

# UC-072 Read a forum — design realization

| Overview | Requirements | Analysis | Design | Implementation | Tests |
| --- | --- | --- | --- | --- | --- |
| [Use cases](../../../01-requirements/use-case-overview.svg) | [Requirements](../../../01-requirements/use-cases/readForum/README.md) | [Analysis](../../../02-analysis/use-cases/readForum/README.md) | **Design** | [Implementation](../../../04-implementation/use-cases/readForum/README.md) | [Tests](../../../04-implementation/use-cases/readForum/README.md#tests) |

Analysis: [README](../../../02-analysis/use-cases/readForum/README.md)

## Elements

| Design element | Kind | Code target |
| --- | --- | --- |
| Forum service | service | `crates/activity/plugins/forum/src/service/list.rs`, `crates/activity/plugins/forum/src/service/messages.rs`, `crates/activity/plugins/forum/src/service/reading.rs`, `crates/activity/plugins/forum/src/service/search.rs` |
| `GET /api/v1/activity_forum/forums/{id}`, `/discussions` and `/search`, `GET /discussions/{id}/messages`, and `POST /reading` of each | API endpoints | `crates/activity/plugins/forum/src/http/mod.rs` |

## Sequence

![Sequence](./sequence.svg)

## Data touched

| Table or entity | Operation |
| --- | --- |
| activity_forum.discussion, message, message_file | select |
| activity_forum.reading | insert, update |
| courses, users | through their services |
