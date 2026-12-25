---
id: UC-102
name: writeToReport
title: Write to the people of a report
status: accepted
origin: requirements
sourceOfTruth: model
---

# UC-102 Write to the people of a report — implementation

| Overview | Requirements | Analysis | Design | Implementation | Tests |
| --- | --- | --- | --- | --- | --- |
| [Use cases](../../../01-requirements/use-case-overview.svg) | [Requirements](../../../01-requirements/use-cases/writeToReport/README.md) | [Analysis](../../../02-analysis/use-cases/writeToReport/README.md) | [Design](../../../03-design/use-cases/writeToReport/README.md) | **Implementation** | [Tests](../../../04-implementation/use-cases/writeToReport/README.md#tests) |

Design: [README](../../../03-design/use-cases/writeToReport/README.md)

## Code

| Element | Kind | Location | Verified |
| --- | --- | --- | --- |
| `Reports::write_to` | service | `crates/reports/src/service/write.rs` | yes |
| `Notify::write_to_each` | service | `crates/notify/src/service/many.rs` | yes |
| `Tasks::enqueue_each_in` | service | `crates/tasks/src/service/queue.rs` | yes |
| `notify.message.many` | permission | `crates/notify/src/permissions/mod.rs` | yes |
| `POST /api/v1/reports/scopes/{scope}/reports/{code}/messages` | API endpoint | `crates/reports/src/http/mod.rs` | yes |
| Write to them | component | `web/src/features/reports/PeopleListed.tsx`, `web/src/features/reports/WriteDialog.tsx` | yes |

## Tests

| Test | Covers | Location | Result |
| --- | --- | --- | --- |
| Each apart, whom the rules let, and within a limit | RN-332, RN-333, A1, A2, A3 | `crates/server/tests/integration/writing.rs` | passing |
| The people of a report, who are not told of it | RN-332 | `crates/server/tests/integration/course_reports.rs` | passing |
| Too many people are said before anybody writes | A1 | `web/tests/unit/people-listed.test.tsx` | passing |
| The dialog says to how many it goes | main | `web/tests/e2e/reports.spec.ts` | passing |
