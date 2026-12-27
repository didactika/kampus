---
id: UC-100
name: readReport
title: Read a report
status: accepted
origin: requirements
sourceOfTruth: model
---

# UC-100 Read a report — design realization

| Overview | Requirements | Analysis | Design | Implementation | Tests |
| --- | --- | --- | --- | --- | --- |
| [Use cases](../../../01-requirements/use-case-overview.svg) | [Requirements](../../../01-requirements/use-cases/readReport/README.md) | [Analysis](../../../02-analysis/use-cases/readReport/README.md) | **Design** | [Implementation](../../../04-implementation/use-cases/readReport/README.md) | [Tests](../../../04-implementation/use-cases/readReport/README.md#tests) |

Analysis: [README](../../../02-analysis/use-cases/readReport/README.md)

## Elements

| Design element | Kind | Code target |
| --- | --- | --- |
| `ReportDeclaration` of `Module.reports` | declaration | `crates/module/src/descriptor/report.rs` |
| `Reports::offered`, `Reports::read` | service | `crates/reports/src/service/read.rs` |
| Who opened a course, who has not come in | report | `crates/activities/src/service/visit_report.rs` |
| Who took part, who completed the course | report | `crates/progress/src/service/declared_reports.rs` |
| Who has not been in, accounts by month | report | `crates/users/src/service/counted.rs` |
| Enrolments by month | report | `crates/enrol/src/service/monthly.rs` |
| Storage by course | report | `crates/courses/src/service/storage.rs` |
| `GET /api/v1/reports/scopes/{scope}/reports` and `/{code}` | API endpoints | `crates/reports/src/http/mod.rs` |

## Sequence

![Sequence](./sequence.svg)

## Data touched

| Table or entity | Operation |
| --- | --- |
| activities.visit, last_visit | select |
| progress.course_state, module_state | select |
| identity.account | select |
| enrol.enrolment, instance | select |
| files.quota | select |
