---
id: UC-042
name: monitorTasks
title: Monitor background tasks
status: accepted
origin: requirements
sourceOfTruth: model
---

# UC-042 Monitor background tasks — design realization

| Overview | Requirements | Analysis | Design | Implementation | Tests |
| --- | --- | --- | --- | --- | --- |
| [Use cases](../../../01-requirements/use-case-overview.svg) | [Requirements](../../../01-requirements/use-cases/monitorTasks/README.md) | [Analysis](../../../02-analysis/use-cases/monitorTasks/README.md) | **Design** | [Implementation](../../../04-implementation/use-cases/monitorTasks/README.md) | [Tests](../../../04-implementation/use-cases/monitorTasks/README.md#tests) |

Analysis: [README](../../../02-analysis/use-cases/monitorTasks/README.md)

## Elements

| Design element | Kind | Code target |
| --- | --- | --- |
| Queue, runtime and schedule | service | `crates/tasks/src/service/` |
| `/api/v1/tasks/jobs`, `/api/v1/tasks/job-types`, `/api/v1/tasks/schedules` | API endpoints | `docs/03-design/api/tasks.openapi.yaml` |
| Background tasks, scheduled tasks | pages | `web/src/features/admin/system/` |

## Sequence

![Sequence](./sequence.svg)

Retrying, cancelling, changing a schedule and running it publish `tasks.job_retried`, `tasks.job_cancelled`, `tasks.schedule_changed` and `tasks.schedule_run`, kept in the audit log with who did it.

## Data touched

| Table or entity | Operation |
| --- | --- |
| tasks.job, tasks.attempt | select, update |
| tasks.schedule, tasks.schedule_tick | update, insert |
