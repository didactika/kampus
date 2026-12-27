---
id: UC-081
name: gradeAssignment
title: Grade an assignment
status: accepted
origin: requirements
sourceOfTruth: model
---

# UC-081 Grade an assignment — implementation

| Overview | Requirements | Analysis | Design | Implementation | Tests |
| --- | --- | --- | --- | --- | --- |
| [Use cases](../../../01-requirements/use-case-overview.svg) | [Requirements](../../../01-requirements/use-cases/gradeAssignment/README.md) | [Analysis](../../../02-analysis/use-cases/gradeAssignment/README.md) | [Design](../../../03-design/use-cases/gradeAssignment/README.md) | **Implementation** | [Tests](../../../04-implementation/use-cases/gradeAssignment/README.md#tests) |

Design: [README](../../../03-design/use-cases/gradeAssignment/README.md)

## Code

| Element | Kind | Location | Verified |
| --- | --- | --- | --- |
| Assignment service | service | `crates/activity/plugins/assignment/src/service/review.rs`, `crates/activity/plugins/assignment/src/service/grade.rs`, `crates/activity/plugins/assignment/src/service/sheet.rs`, `crates/activity/plugins/assignment/src/service/archive.rs`, `crates/activity/plugins/assignment/src/service/dates.rs`, `crates/activity/plugins/assignment/src/service/tell.rs` | yes |
| `GET /api/v1/activity_assignment/assignments/{id}/submissions` and `/{work}`, its `/around`, `PUT /grade`, `PUT /dates` and `POST /return`; for several at once, `POST /grades`, `GET` and `POST /sheet` and `GET /archive` | API endpoints | `crates/activity/plugins/assignment/src/http/mod.rs` | yes |
| List of the submissions and page where one is graded | component | `crates/activity/plugins/assignment/web/src/SubmissionsPage.tsx`, `crates/activity/plugins/assignment/web/src/Submissions.tsx`, `crates/activity/plugins/assignment/web/src/Review.tsx`, `crates/activity/plugins/assignment/web/src/GradeForm.tsx`, `crates/activity/plugins/assignment/web/src/useQuickGrades.tsx`, `crates/activity/plugins/assignment/web/src/SheetDialog.tsx`, `crates/activity/plugins/assignment/web/src/useOwnDates.tsx` | yes |

## Tests

| Test | Covers | Location | Result |
| --- | --- | --- | --- |
| Grades, the gradebook, what its author reads and the history | RN-287 to RN-290 | `crates/activity/plugins/assignment/tests/integration/grading.rs` | passing |
| The list, its pages and how many wait | RN-286 | `crates/activity/plugins/assignment/tests/integration/people.rs` | passing |
| Separate groups and drafts | RN-285, RN-286 | `crates/activity/plugins/assignment/tests/integration/files.rs` | passing |
| Giving work back | RN-291 | `crates/activity/plugins/assignment/tests/integration/handing.rs` | passing |
| Order, late work, several graded at once, the sheet and the file with the work of all | RN-293 to RN-296, A6 to A8 | `crates/activity/plugins/assignment/tests/integration/quantity.rs` | passing |
| The dates of one person, closing and opening again | RN-297, A9 | `crates/activity/plugins/assignment/tests/integration/dates.rs` | passing |
| What the author and whoever grades are told | RN-298 | `crates/activity/plugins/assignment/tests/integration/telling.rs` | passing |
| Several are graded in the list and with a sheet, in a browser | A6 to A8 | `web/tests/e2e/assignment.spec.ts` | passing |
| One is graded after another with the keyboard, and one is given back, in a browser | Main flow, A3 | `web/tests/e2e/assignment.spec.ts` | passing |
