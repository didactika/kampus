---
id: UC-080
name: handInAssignment
title: Hand in an assignment
status: accepted
origin: requirements
sourceOfTruth: model
---

# UC-080 Hand in an assignment — design realization

| Overview | Requirements | Analysis | Design | Implementation | Tests |
| --- | --- | --- | --- | --- | --- |
| [Use cases](../../../01-requirements/use-case-overview.svg) | [Requirements](../../../01-requirements/use-cases/handInAssignment/README.md) | [Analysis](../../../02-analysis/use-cases/handInAssignment/README.md) | **Design** | [Implementation](../../../04-implementation/use-cases/handInAssignment/README.md) | [Tests](../../../04-implementation/use-cases/handInAssignment/README.md#tests) |

Analysis: [README](../../../02-analysis/use-cases/handInAssignment/README.md)

## Elements

| Design element | Kind | Code target |
| --- | --- | --- |
| Assignment service | service | `crates/activity/plugins/assignment/src/service/work.rs`, `crates/activity/plugins/assignment/src/service/rules.rs`, `crates/activity/plugins/assignment/src/service/files.rs` |
| `GET /api/v1/activity_assignment/assignments/{id}`, `PUT /work` and `POST /work/take-back` | API endpoints | `crates/activity/plugins/assignment/src/http/mod.rs` |
| Page of the assignment, where work is written and handed in | component | `crates/activity/plugins/assignment/web/src/AssignmentView.tsx`, `crates/activity/plugins/assignment/web/src/WhereYouStand.tsx`, `crates/activity/plugins/assignment/web/src/MyWork.tsx`, `crates/activity/plugins/assignment/web/src/GivenGrade.tsx` |

## Sequence

![Sequence](./sequence.svg)

## Data touched

| Table or entity | Operation |
| --- | --- |
| activity_assignment.submission | insert, update |
| activity_assignment.submission_file | insert, update, delete |
| activity_assignment.history | insert |
| files.file | through the files service |
| progress.module_state | through the progress service |
