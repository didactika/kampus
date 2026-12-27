---
id: UC-081
name: gradeAssignment
title: Grade an assignment
status: accepted
origin: requirements
sourceOfTruth: model
---

# UC-081 Grade an assignment — design realization

| Overview | Requirements | Analysis | Design | Implementation | Tests |
| --- | --- | --- | --- | --- | --- |
| [Use cases](../../../01-requirements/use-case-overview.svg) | [Requirements](../../../01-requirements/use-cases/gradeAssignment/README.md) | [Analysis](../../../02-analysis/use-cases/gradeAssignment/README.md) | **Design** | [Implementation](../../../04-implementation/use-cases/gradeAssignment/README.md) | [Tests](../../../04-implementation/use-cases/gradeAssignment/README.md#tests) |

Analysis: [README](../../../02-analysis/use-cases/gradeAssignment/README.md)

## Elements

| Design element | Kind | Code target |
| --- | --- | --- |
| Assignment service | service | `crates/activity/plugins/assignment/src/service/review.rs`, `crates/activity/plugins/assignment/src/service/grade.rs`, `crates/activity/plugins/assignment/src/service/sheet.rs`, `crates/activity/plugins/assignment/src/service/archive.rs`, `crates/activity/plugins/assignment/src/service/dates.rs`, `crates/activity/plugins/assignment/src/service/tell.rs` |
| `GET /api/v1/activity_assignment/assignments/{id}/submissions` and `/{work}`, its `/around`, `PUT /grade`, `PUT /dates` and `POST /return`; for several at once, `POST /grades`, `GET` and `POST /sheet` and `GET /archive` | API endpoints | `crates/activity/plugins/assignment/src/http/mod.rs` |
| List of the submissions and page where one is graded | component | `crates/activity/plugins/assignment/web/src/SubmissionsPage.tsx`, `crates/activity/plugins/assignment/web/src/Submissions.tsx`, `crates/activity/plugins/assignment/web/src/Review.tsx`, `crates/activity/plugins/assignment/web/src/GradeForm.tsx`, `crates/activity/plugins/assignment/web/src/useQuickGrades.tsx`, `crates/activity/plugins/assignment/web/src/SheetDialog.tsx`, `crates/activity/plugins/assignment/web/src/useOwnDates.tsx` |

## Sequence

![Sequence](./sequence.svg)

## Data touched

| Table or entity | Operation |
| --- | --- |
| activity_assignment.submission | select, update |
| activity_assignment.grade | insert, update, delete |
| activity_assignment.feedback_file | insert, update, delete |
| activity_assignment.history | insert, select |
| records.grade | through the records service |
| activities.exception | through the activities service |
| notify.notification | through the notifications service |
| progress.module_state | through the progress service |
