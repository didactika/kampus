---
id: UC-080
name: handInAssignment
title: Hand in an assignment
status: accepted
origin: requirements
sourceOfTruth: model
---

# UC-080 Hand in an assignment — implementation

| Overview | Requirements | Analysis | Design | Implementation | Tests |
| --- | --- | --- | --- | --- | --- |
| [Use cases](../../../01-requirements/use-case-overview.svg) | [Requirements](../../../01-requirements/use-cases/handInAssignment/README.md) | [Analysis](../../../02-analysis/use-cases/handInAssignment/README.md) | [Design](../../../03-design/use-cases/handInAssignment/README.md) | **Implementation** | [Tests](../../../04-implementation/use-cases/handInAssignment/README.md#tests) |

Design: [README](../../../03-design/use-cases/handInAssignment/README.md)

## Code

| Element | Kind | Location | Verified |
| --- | --- | --- | --- |
| Assignment service | service | `crates/activity/plugins/assignment/src/service/work.rs`, `crates/activity/plugins/assignment/src/service/rules.rs`, `crates/activity/plugins/assignment/src/service/files.rs` | yes |
| `GET /api/v1/activity_assignment/assignments/{id}`, `PUT /work` and `POST /work/take-back` | API endpoints | `crates/activity/plugins/assignment/src/http/mod.rs` | yes |
| Page of the assignment, where work is written and handed in | component | `crates/activity/plugins/assignment/web/src/AssignmentView.tsx`, `crates/activity/plugins/assignment/web/src/WhereYouStand.tsx`, `crates/activity/plugins/assignment/web/src/MyWork.tsx`, `crates/activity/plugins/assignment/web/src/GivenGrade.tsx` | yes |

## Tests

| Test | Covers | Location | Result |
| --- | --- | --- | --- |
| Drafts, handing in, taking back and what is refused | RN-280, RN-282 to RN-284, RN-289, RN-290 | `crates/activity/plugins/assignment/tests/integration/handing.rs` | passing |
| Dates, more time and late work | RN-281, RN-291 | `crates/activity/plugins/assignment/tests/integration/dates.rs` | passing |
| Who reads the files | RN-285, RN-286 | `crates/activity/plugins/assignment/tests/integration/files.rs` | passing |
| Work is written, kept, handed in with a file and taken back, and its grade read, in a browser | Main flow | `web/tests/e2e/assignment.spec.ts` | passing |
