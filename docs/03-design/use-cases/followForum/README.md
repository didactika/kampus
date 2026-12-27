---
id: UC-076
name: followForum
title: Follow a forum
status: accepted
origin: requirements
sourceOfTruth: model
---

# UC-076 Follow a forum — design realization

| Overview | Requirements | Analysis | Design | Implementation | Tests |
| --- | --- | --- | --- | --- | --- |
| [Use cases](../../../01-requirements/use-case-overview.svg) | [Requirements](../../../01-requirements/use-cases/followForum/README.md) | [Analysis](../../../02-analysis/use-cases/followForum/README.md) | **Design** | [Implementation](../../../04-implementation/use-cases/followForum/README.md) | [Tests](../../../04-implementation/use-cases/followForum/README.md#tests) |

Analysis: [README](../../../02-analysis/use-cases/followForum/README.md)

## Elements

| Design element | Kind | Code target |
| --- | --- | --- |
| Forum service | service | `crates/activity/plugins/forum/src/service/follow.rs`, `crates/activity/plugins/forum/src/service/tell.rs`, `crates/activity/plugins/forum/src/service/summarise.rs` |
| `PUT /api/v1/activity_forum/forums/{id}/following`, `/discussions/{id}/following` and `/following` | API endpoints | `crates/activity/plugins/forum/src/http/mod.rs` |
| `activity_forum.tell` and `activity_forum.summarise` | jobs | `crates/activity/plugins/forum/src/jobs/mod.rs` |

## Sequence

![Sequence](./sequence.svg)

## Data touched

| Table or entity | Operation |
| --- | --- |
| activity_forum.following, discussion_following, person | insert, update |
| activity_forum.summary_item | insert, delete |
| tasks.job | through the tasks service |
| notify.notification | through the notifications service |
