---
id: UC-076
name: followForum
title: Follow a forum
status: accepted
origin: requirements
sourceOfTruth: model
---

# UC-076 Follow a forum — implementation

| Overview | Requirements | Analysis | Design | Implementation | Tests |
| --- | --- | --- | --- | --- | --- |
| [Use cases](../../../01-requirements/use-case-overview.svg) | [Requirements](../../../01-requirements/use-cases/followForum/README.md) | [Analysis](../../../02-analysis/use-cases/followForum/README.md) | [Design](../../../03-design/use-cases/followForum/README.md) | **Implementation** | [Tests](../../../04-implementation/use-cases/followForum/README.md#tests) |

Design: [README](../../../03-design/use-cases/followForum/README.md)

## Code

| Element | Kind | Location | Verified |
| --- | --- | --- | --- |
| Forum service | service | `crates/activity/plugins/forum/src/service/follow.rs`, `crates/activity/plugins/forum/src/service/tell.rs`, `crates/activity/plugins/forum/src/service/summarise.rs` | yes |
| `PUT /api/v1/activity_forum/forums/{id}/following`, `/discussions/{id}/following` and `/following` | API endpoints | `crates/activity/plugins/forum/src/http/mod.rs` | yes |
| `activity_forum.tell` and `activity_forum.summarise` | jobs | `crates/activity/plugins/forum/src/jobs/mod.rs` | yes |

## Tests

| Test | Covers | Location | Result |
| --- | --- | --- | --- |
| Whoever writes follows, and is told once | RN-352, RN-353 | `crates/activity/plugins/forum/tests/integration/following.rs` | passing |
| Announcements reach everybody | RN-352 | `crates/activity/plugins/forum/tests/integration/following.rs` | passing |
| Nobody is told of what they would not find | RN-353 | `crates/activity/plugins/forum/tests/integration/following.rs` | passing |
| Answers that wait and answers to one person | RN-353 | `crates/activity/plugins/forum/tests/integration/following.rs` | passing |
| One notice a day | RN-354 | `crates/activity/plugins/forum/tests/integration/following.rs` | passing |
