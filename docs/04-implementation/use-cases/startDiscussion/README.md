---
id: UC-073
name: startDiscussion
title: Start a discussion
status: accepted
origin: requirements
sourceOfTruth: model
---

# UC-073 Start a discussion — implementation

| Overview | Requirements | Analysis | Design | Implementation | Tests |
| --- | --- | --- | --- | --- | --- |
| [Use cases](../../../01-requirements/use-case-overview.svg) | [Requirements](../../../01-requirements/use-cases/startDiscussion/README.md) | [Analysis](../../../02-analysis/use-cases/startDiscussion/README.md) | [Design](../../../03-design/use-cases/startDiscussion/README.md) | **Implementation** | [Tests](../../../04-implementation/use-cases/startDiscussion/README.md#tests) |

Design: [README](../../../03-design/use-cases/startDiscussion/README.md)

## Code

| Element | Kind | Location | Verified |
| --- | --- | --- | --- |
| Forum service | service | `crates/activity/plugins/forum/src/service/write.rs`, `crates/activity/plugins/forum/src/service/here.rs`, `crates/activity/plugins/forum/src/service/rules.rs` | yes |
| `POST /api/v1/activity_forum/forums/{id}/discussions` | API endpoint | `crates/activity/plugins/forum/src/http/mod.rs` | yes |

## Tests

| Test | Covers | Location | Result |
| --- | --- | --- | --- |
| Who starts discussions in each kind | RN-340 | `crates/activity/plugins/forum/tests/integration/kinds.rs` | passing |
| For groups, each with its files | RN-341 | `crates/activity/plugins/forum/tests/integration/files.rs` | passing |
| Until when, one each and some messages in some hours | RN-347 | `crates/activity/plugins/forum/tests/integration/limits.rs` | passing |
| Two at once make one | RN-347, RN-351 | `crates/activity/plugins/forum/tests/integration/together.rs` | passing |
