---
id: UC-103
name: scheduleReport
title: Send a report by email each week or month
status: accepted
origin: requirements
sourceOfTruth: model
---

# UC-103 Send a report by email each week or month — design realization

| Overview | Requirements | Analysis | Design | Implementation | Tests |
| --- | --- | --- | --- | --- | --- |
| [Use cases](../../../01-requirements/use-case-overview.svg) | [Requirements](../../../01-requirements/use-cases/scheduleReport/README.md) | [Analysis](../../../02-analysis/use-cases/scheduleReport/README.md) | **Design** | [Implementation](../../../04-implementation/use-cases/scheduleReport/README.md) | [Tests](../../../04-implementation/use-cases/scheduleReport/README.md#tests) |

Analysis: [README](../../../02-analysis/use-cases/scheduleReport/README.md)

## Elements

| Design element | Kind | Code target |
| --- | --- | --- |
| `Reports::arrange`, `rearrange`, `stop_sending`, `schedules`, `readers` | service | `crates/reports/src/service/schedule.rs` |
| `Reports::begin_sending`, `end_sending` | service | `crates/reports/src/service/send.rs` |
| `reports.send`, `reports.export` | jobs | `crates/reports/src/jobs/mod.rs` |
| `reports.sent`, `reports.not_sent`, `reports.stopped` | notification types | `crates/reports/src/settings/notifications.rs` |
| `/api/v1/reports/scopes/{scope}/schedules`, `/reports/{code}/schedules`, `/reports/{code}/readers` | API endpoints | `crates/reports/src/http/schedules.rs` |
| Send by email | component | `web/src/features/reports/ScheduleDialog.tsx` |
| Sent by email | component | `web/src/features/reports/ReportSchedules.tsx` |

## Sequence

![Sequence](./sequence.svg)

## Data touched

| Table or entity | Operation |
| --- | --- |
| reports.schedule | insert, update, delete |
| reports.schedule_reader | insert, delete |
| reports.export | insert, update |
| notify.notification, delivery | insert |
