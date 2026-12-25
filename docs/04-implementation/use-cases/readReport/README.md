---
id: UC-100
name: readReport
title: Read a report
status: accepted
origin: requirements
sourceOfTruth: model
---

# UC-100 Read a report — implementation

| Overview | Requirements | Analysis | Design | Implementation | Tests |
| --- | --- | --- | --- | --- | --- |
| [Use cases](../../../01-requirements/use-case-overview.svg) | [Requirements](../../../01-requirements/use-cases/readReport/README.md) | [Analysis](../../../02-analysis/use-cases/readReport/README.md) | [Design](../../../03-design/use-cases/readReport/README.md) | **Implementation** | [Tests](../../../04-implementation/use-cases/readReport/README.md#tests) |

Design: [README](../../../03-design/use-cases/readReport/README.md)

## Code

| Element | Kind | Location | Verified |
| --- | --- | --- | --- |
| `ReportDeclaration` of `Module.reports` | declaration | `crates/module/src/descriptor/report.rs` | yes |
| `Reports::offered`, `Reports::read` | service | `crates/reports/src/service/read.rs` | yes |
| Who opened a course, who has not come in | report | `crates/activities/src/service/visit_report.rs` | yes |
| Who took part, who completed the course | report | `crates/progress/src/service/declared_reports.rs` | yes |
| Who has not been in, accounts by month | report | `crates/users/src/service/counted.rs` | yes |
| Enrolments by month | report | `crates/enrol/src/service/monthly.rs` | yes |
| Storage by course | report | `crates/courses/src/service/storage.rs` | yes |
| `GET /api/v1/reports/scopes/{scope}/reports` and `/{code}` | API endpoints | `crates/reports/src/http/mod.rs` | yes |

## Tests

| Test | Covers | Location | Result |
| --- | --- | --- | --- |
| Reports are offered to whoever may read them there | RN-326 | `crates/reports/tests/integration/reading.rs` | passing |
| A report takes only what it may be narrowed by | A3, A4 | `crates/reports/tests/integration/reading.rs` | passing |
| Who opened what, without what the reader does not see | RN-327, RN-328 | `crates/server/tests/integration/course_reports.rs` | passing |
| Taking part is what the type says | RN-329 | `crates/server/tests/integration/course_reports.rs` | passing |
| Accounts and enrolments in the months of the campus | RN-331 | `crates/server/tests/integration/campus_reports.rs` | passing |
