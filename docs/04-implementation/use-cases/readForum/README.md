---
id: UC-072
name: readForum
title: Read a forum
status: accepted
origin: requirements
sourceOfTruth: model
---

# UC-072 Read a forum — implementation

| Overview | Requirements | Analysis | Design | Implementation | Tests |
| --- | --- | --- | --- | --- | --- |
| [Use cases](../../../01-requirements/use-case-overview.svg) | [Requirements](../../../01-requirements/use-cases/readForum/README.md) | [Analysis](../../../02-analysis/use-cases/readForum/README.md) | [Design](../../../03-design/use-cases/readForum/README.md) | **Implementation** | [Tests](../../../04-implementation/use-cases/readForum/README.md#tests) |

Design: [README](../../../03-design/use-cases/readForum/README.md)

## Code

| Element | Kind | Location | Verified |
| --- | --- | --- | --- |
| Forum service | service | `crates/activity/plugins/forum/src/service/list.rs`, `crates/activity/plugins/forum/src/service/messages.rs`, `crates/activity/plugins/forum/src/service/reading.rs`, `crates/activity/plugins/forum/src/service/search.rs` | yes |
| `GET /api/v1/activity_forum/forums/{id}`, `/discussions` and `/search`, `GET /discussions/{id}/messages`, and `POST /reading` of each | API endpoints | `crates/activity/plugins/forum/src/http/mod.rs` | yes |

## Tests

| Test | Covers | Location | Result |
| --- | --- | --- | --- |
| What is new is counted until it is shown | RN-344 | `crates/activity/plugins/forum/tests/integration/reading.rs` | passing |
| Groups apart, and groups that see each other | RN-341 | `crates/activity/plugins/forum/tests/integration/groups.rs` | passing |
| The answers to a question wait for theirs | RN-342 | `crates/activity/plugins/forum/tests/integration/waiting.rs` | passing |
| A message is found by its words | RN-349 | `crates/activity/plugins/forum/tests/integration/searching.rs` | passing |
