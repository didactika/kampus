---
id: UC-075
name: keepForumInOrder
title: Keep a forum in order
status: accepted
origin: requirements
sourceOfTruth: model
---

# UC-075 Keep a forum in order — implementation

| Overview | Requirements | Analysis | Design | Implementation | Tests |
| --- | --- | --- | --- | --- | --- |
| [Use cases](../../../01-requirements/use-case-overview.svg) | [Requirements](../../../01-requirements/use-cases/keepForumInOrder/README.md) | [Analysis](../../../02-analysis/use-cases/keepForumInOrder/README.md) | [Design](../../../03-design/use-cases/keepForumInOrder/README.md) | **Implementation** | [Tests](../../../04-implementation/use-cases/keepForumInOrder/README.md#tests) |

Design: [README](../../../03-design/use-cases/keepForumInOrder/README.md)

## Code

| Element | Kind | Location | Verified |
| --- | --- | --- | --- |
| Forum service | service | `crates/activity/plugins/forum/src/service/manage.rs` | yes |
| `PATCH /api/v1/activity_forum/discussions/{id}` and `DELETE /messages/{id}` | API endpoints | `crates/activity/plugins/forum/src/http/mod.rs` | yes |

## Tests

| Test | Covers | Location | Result |
| --- | --- | --- | --- |
| First, closed, and closed by itself | RN-347, RN-348 | `crates/activity/plugins/forum/tests/integration/arranging.rs` | passing |
| What a message was before each change, and for how long it may change | RN-345 | `crates/activity/plugins/forum/tests/integration/versions.rs` | passing |
| What stays of a deleted message | RN-345 | `crates/activity/plugins/forum/tests/integration/talking.rs` | passing |
