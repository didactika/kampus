---
id: UC-102
name: writeToReport
title: Write to the people of a report
status: accepted
origin: requirements
sourceOfTruth: model
---

# UC-102 Write to the people of a report — design realization

| Overview | Requirements | Analysis | Design | Implementation | Tests |
| --- | --- | --- | --- | --- | --- |
| [Use cases](../../../01-requirements/use-case-overview.svg) | [Requirements](../../../01-requirements/use-cases/writeToReport/README.md) | [Analysis](../../../02-analysis/use-cases/writeToReport/README.md) | **Design** | [Implementation](../../../04-implementation/use-cases/writeToReport/README.md) | [Tests](../../../04-implementation/use-cases/writeToReport/README.md#tests) |

Analysis: [README](../../../02-analysis/use-cases/writeToReport/README.md)

## Elements

| Design element | Kind | Code target |
| --- | --- | --- |
| `Reports::write_to` | service | `crates/reports/src/service/write.rs` |
| `Notify::write_to_each` | service | `crates/notify/src/service/many.rs` |
| `Tasks::enqueue_each_in` | service | `crates/tasks/src/service/queue.rs` |
| `notify.message.many` | permission | `crates/notify/src/permissions/mod.rs` |
| `POST /api/v1/reports/scopes/{scope}/reports/{code}/messages` | API endpoint | `crates/reports/src/http/mod.rs` |
| Write to them | component | `web/src/features/reports/WriteDialog.tsx` |

## Sequence

![Sequence](./sequence.svg)

## Data touched

| Table or entity | Operation |
| --- | --- |
| notify.conversation, member | insert |
| notify.message | insert |
| tasks.job | insert |
