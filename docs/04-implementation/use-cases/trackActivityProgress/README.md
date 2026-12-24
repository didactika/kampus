---
id: UC-030
name: trackActivityProgress
title: Track activity progress
status: accepted
origin: requirements
sourceOfTruth: model
---

# UC-030 Track activity progress — implementation

| Overview | Requirements | Analysis | Design | Implementation | Tests |
| --- | --- | --- | --- | --- | --- |
| [Use cases](../../../01-requirements/use-case-overview.svg) | [Requirements](../../../01-requirements/use-cases/trackActivityProgress/README.md) | [Analysis](../../../02-analysis/use-cases/trackActivityProgress/README.md) | [Design](../../../03-design/use-cases/trackActivityProgress/README.md) | **Implementation** | [Tests](../../../04-implementation/use-cases/trackActivityProgress/README.md#tests) |

Design: [README](../../../03-design/use-cases/trackActivityProgress/README.md)

## Code

| Element | Kind | Location | Verified |
| --- | --- | --- | --- |
| Progress evaluator | service | `crates/progress/src/activity.rs` | no (to build) |
| progress endpoints | API endpoints | `docs/03-design/api/progress.openapi.yaml` | no (to build) |
| Progress of a course: that of everyone, or the own one | client | `web/src/features/course/progress/` | yes |

## Tests

| Test | Covers | Location | Result |
| --- | --- | --- | --- |
| Unit and integration tests of the module | RN-115, RN-116, RN-123 | `crates/progress/tests/` | planned |
| The own progress in the tab of the course | Main flow | `web/tests/e2e/frame.spec.ts` | done |
