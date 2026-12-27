---
id: UC-103
name: scheduleReport
title: Send a report by email each week or month
status: accepted
origin: requirements
sourceOfTruth: model
---

# UC-103 Send a report by email each week or month — implementation

| Overview | Requirements | Analysis | Design | Implementation | Tests |
| --- | --- | --- | --- | --- | --- |
| [Use cases](../../../01-requirements/use-case-overview.svg) | [Requirements](../../../01-requirements/use-cases/scheduleReport/README.md) | [Analysis](../../../02-analysis/use-cases/scheduleReport/README.md) | [Design](../../../03-design/use-cases/scheduleReport/README.md) | **Implementation** | [Tests](../../../04-implementation/use-cases/scheduleReport/README.md#tests) |

Design: [README](../../../03-design/use-cases/scheduleReport/README.md)

## Code

| Element | Kind | Location | Verified |
| --- | --- | --- | --- |
| `Reports::arrange`, `rearrange`, `stop_sending`, `schedules`, `readers` | service | `crates/reports/src/service/schedule.rs` | yes |
| `Reports::begin_sending`, `end_sending` | service | `crates/reports/src/service/send.rs` | yes |
| `reports.send`, `reports.export` | jobs | `crates/reports/src/jobs/mod.rs` | yes |
| `reports.sent`, `reports.not_sent`, `reports.stopped` | notification types | `crates/reports/src/settings/notifications.rs` | yes |
| `/api/v1/reports/scopes/{scope}/schedules`, `/reports/{code}/schedules`, `/reports/{code}/readers` | API endpoints | `crates/reports/src/http/schedules.rs` | yes |
| Send by email | component | `web/src/features/reports/ScheduleDialog.tsx` | yes |
| Sent by email | component | `web/src/features/reports/ReportSchedules.tsx` | yes |

## Tests

| Test | Covers | Location | Result |
| --- | --- | --- | --- |
| When it goes and of which days | RN-335 | `crates/reports/tests/integration/sending.rs` | passing |
| Who receives it, with whose rights, and who is told of who did not | RN-334, RN-336, A1, A2, A3, A4 | `crates/reports/tests/integration/sending.rs` | passing |
| The routes and the email with its link | main | `crates/server/tests/integration/mail.rs` | passing |
| Arranged, changed and stopped from the page | main, A4 | `web/tests/e2e/reports.spec.ts` | passing |
