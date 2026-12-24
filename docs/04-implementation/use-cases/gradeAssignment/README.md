---
id: UC-081
name: gradeAssignment
title: Grade an assignment
status: accepted
origin: requirements
sourceOfTruth: model
---

# UC-081 Grade an assignment — implementation

| Overview | Requirements | Analysis | Design | Implementation | Tests |
| --- | --- | --- | --- | --- | --- |
| [Use cases](../../../01-requirements/use-case-overview.svg) | [Requirements](../../../01-requirements/use-cases/gradeAssignment/README.md) | [Analysis](../../../02-analysis/use-cases/gradeAssignment/README.md) | [Design](../../../03-design/use-cases/gradeAssignment/README.md) | **Implementation** | [Tests](../../../04-implementation/use-cases/gradeAssignment/README.md#tests) |

Design: [README](../../../03-design/use-cases/gradeAssignment/README.md)

## Code

| Element | Kind | Location | Verified |
| --- | --- | --- | --- |
| Assignment service | service | `crates/activity/plugins/assignment/src/service/review.rs`, `crates/activity/plugins/assignment/src/service/grade.rs` | yes |
| `GET /api/v1/activity_assignment/assignments/{id}/submissions` and `/{work}`, `PUT /grade` and `POST /return` | API endpoints | `crates/activity/plugins/assignment/src/http/mod.rs` | yes |

## Tests

| Test | Covers | Location | Result |
| --- | --- | --- | --- |
| Grades, the gradebook, what its author reads and the history | RN-287 to RN-290 | `crates/activity/plugins/assignment/tests/integration/grading.rs` | passing |
| The list, its pages and how many wait | RN-286 | `crates/activity/plugins/assignment/tests/integration/people.rs` | passing |
| Separate groups and drafts | RN-285, RN-286 | `crates/activity/plugins/assignment/tests/integration/files.rs` | passing |
| Giving work back | RN-291 | `crates/activity/plugins/assignment/tests/integration/handing.rs` | passing |
