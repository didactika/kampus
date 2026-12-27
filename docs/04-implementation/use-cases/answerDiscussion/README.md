---
id: UC-074
name: answerDiscussion
title: Answer in a discussion
status: accepted
origin: requirements
sourceOfTruth: model
---

# UC-074 Answer in a discussion — implementation

| Overview | Requirements | Analysis | Design | Implementation | Tests |
| --- | --- | --- | --- | --- | --- |
| [Use cases](../../../01-requirements/use-case-overview.svg) | [Requirements](../../../01-requirements/use-cases/answerDiscussion/README.md) | [Analysis](../../../02-analysis/use-cases/answerDiscussion/README.md) | [Design](../../../03-design/use-cases/answerDiscussion/README.md) | **Implementation** | [Tests](../../../04-implementation/use-cases/answerDiscussion/README.md#tests) |

Design: [README](../../../03-design/use-cases/answerDiscussion/README.md)

## Code

| Element | Kind | Location | Verified |
| --- | --- | --- | --- |
| Forum service | service | `crates/activity/plugins/forum/src/service/write.rs`, `crates/activity/plugins/forum/src/service/files.rs` | yes |
| `POST /api/v1/activity_forum/discussions/{id}/messages`, and `PUT` and `DELETE /messages/{id}` | API endpoints | `crates/activity/plugins/forum/src/http/mod.rs` | yes |

## Tests

| Test | Covers | Location | Result |
| --- | --- | --- | --- |
| Answers in order, sent twice, changed and deleted | RN-343, RN-345, RN-351 | `crates/activity/plugins/forum/tests/integration/talking.rs` | passing |
| An answer for one person alone, of which nothing tells the others | RN-346 | `crates/activity/plugins/forum/tests/integration/waiting.rs` | passing |
| Many at once come one after another | RN-343 | `crates/activity/plugins/forum/tests/integration/together.rs` | passing |
