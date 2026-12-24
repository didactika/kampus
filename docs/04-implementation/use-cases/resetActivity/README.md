---
id: UC-061
name: resetActivity
title: Start an activity again
status: accepted
origin: requirements
sourceOfTruth: model
---

# UC-061 Start an activity again — implementation

| Overview | Requirements | Analysis | Design | Implementation | Tests |
| --- | --- | --- | --- | --- | --- |
| [Use cases](../../../01-requirements/use-case-overview.svg) | [Requirements](../../../01-requirements/use-cases/resetActivity/README.md) | [Analysis](../../../02-analysis/use-cases/resetActivity/README.md) | [Design](../../../03-design/use-cases/resetActivity/README.md) | **Implementation** | [Tests](../../../04-implementation/use-cases/resetActivity/README.md#tests) |

Design: [README](../../../03-design/use-cases/resetActivity/README.md)

## Code

| Element | Kind | Location | Verified |
| --- | --- | --- | --- |
| Course module service | service | `crates/activities/src/service/reset.rs` | yes |
| `POST /api/v1/activities/course-modules/{id}/reset` | API endpoint | `crates/activities/src/http/mod.rs` | yes |
| Life of the grades and of the progress | hooks | `crates/records/src/service/lifecycle.rs`, `crates/progress/src/service/lifecycle.rs` | yes |

## Tests

| Test | Covers | Location | Result |
| --- | --- | --- | --- |
| What starts again and what stays | RN-235, RN-236 | `crates/activities/tests/integration/lifecycle.rs`, `crates/records/tests/integration/lifecycle.rs`, `crates/progress/tests/integration/lifecycle.rs` | passing |
| Any type of activity starts again and people take part in it anew | RN-236 | `crates/activity/tests/support/kit.rs` | passing |
| Who may, over the API | RN-236 | `crates/server/tests/integration/activities.rs` | passing |
