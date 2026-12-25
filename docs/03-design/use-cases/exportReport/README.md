---
id: UC-101
name: exportReport
title: Take a report to a file
status: accepted
origin: requirements
sourceOfTruth: model
---

# UC-101 Take a report to a file — design realization

| Overview | Requirements | Analysis | Design | Implementation | Tests |
| --- | --- | --- | --- | --- | --- |
| [Use cases](../../../01-requirements/use-case-overview.svg) | [Requirements](../../../01-requirements/use-cases/exportReport/README.md) | [Analysis](../../../02-analysis/use-cases/exportReport/README.md) | **Design** | [Implementation](../../../04-implementation/use-cases/exportReport/README.md) | [Tests](../../../04-implementation/use-cases/exportReport/README.md#tests) |

Analysis: [README](../../../02-analysis/use-cases/exportReport/README.md)

## Elements

| Design element | Kind | Code target |
| --- | --- | --- |
| `Reports::request_export`, `run_exports`, `expire_exports` | service | `crates/reports/src/service/export.rs`, `crates/reports/src/service/remove.rs` |
| The lines of the file | service | `crates/reports/src/service/csv.rs` |
| `reports.export`, `reports.export_expire` | jobs | `crates/reports/src/jobs/mod.rs` |
| File area `reports.export` | declaration | `crates/reports/src/settings/files.rs` |
| `POST /api/v1/reports/scopes/{scope}/reports/{code}/exports`, `GET /api/v1/reports/scopes/{scope}/exports` | API endpoints | `crates/reports/src/http/mod.rs` |

## Sequence

![Sequence](./sequence.svg)

## Data touched

| Table or entity | Operation |
| --- | --- |
| reports.export | insert, update, delete |
| files.file | insert, delete |
| tasks.job | insert |
