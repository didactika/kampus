---
id: UC-101
name: exportReport
title: Take a report to a file
status: accepted
origin: requirements
sourceOfTruth: model
---

# UC-101 Take a report to a file — implementation

| Overview | Requirements | Analysis | Design | Implementation | Tests |
| --- | --- | --- | --- | --- | --- |
| [Use cases](../../../01-requirements/use-case-overview.svg) | [Requirements](../../../01-requirements/use-cases/exportReport/README.md) | [Analysis](../../../02-analysis/use-cases/exportReport/README.md) | [Design](../../../03-design/use-cases/exportReport/README.md) | **Implementation** | [Tests](../../../04-implementation/use-cases/exportReport/README.md#tests) |

Design: [README](../../../03-design/use-cases/exportReport/README.md)

## Code

| Element | Kind | Location | Verified |
| --- | --- | --- | --- |
| `Reports::request_export`, `run_exports`, `expire_exports` | service | `crates/reports/src/service/export.rs`, `crates/reports/src/service/remove.rs` | yes |
| The lines of the file | service | `crates/reports/src/service/csv.rs` | yes |
| `reports.export`, `reports.export_expire` | jobs | `crates/reports/src/jobs/mod.rs` | yes |
| File area `reports.export` | declaration | `crates/reports/src/settings/files.rs` | yes |
| `POST /api/v1/reports/scopes/{scope}/reports/{code}/exports`, `GET /api/v1/reports/scopes/{scope}/exports` | API endpoints | `crates/reports/src/http/mod.rs` | yes |

## Tests

| Test | Covers | Location | Result |
| --- | --- | --- | --- |
| Every row with its titles, and nothing a spreadsheet would run | RN-330 | `crates/reports/tests/integration/files.rs` | passing |
| The rights of when it is written, and one that fails stops no other | RN-330, A2 | `crates/reports/tests/integration/files.rs` | passing |
| Read only by whoever asked | RN-330 | `crates/reports/tests/integration/files.rs` | passing |
| A file that cannot go stays with what was asked | RN-330 | `crates/reports/tests/integration/files.rs` | passing |
| Five at most, and a week | A1, A4 | `crates/reports/tests/integration/files.rs` | passing |
| A report of a course through the server | main | `crates/server/tests/integration/course_reports.rs` | passing |
