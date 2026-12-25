---
id: UC-068
name: reviewChoice
title: See who chose what
status: accepted
origin: requirements
sourceOfTruth: model
---

# UC-068 See who chose what — implementation

| Overview | Requirements | Analysis | Design | Implementation | Tests |
| --- | --- | --- | --- | --- | --- |
| [Use cases](../../../01-requirements/use-case-overview.svg) | [Requirements](../../../01-requirements/use-cases/reviewChoice/README.md) | [Analysis](../../../02-analysis/use-cases/reviewChoice/README.md) | [Design](../../../03-design/use-cases/reviewChoice/README.md) | **Implementation** | [Tests](../../../04-implementation/use-cases/reviewChoice/README.md#tests) |

Design: [README](../../../03-design/use-cases/reviewChoice/README.md)

## Code

| Element | Kind | Location | Verified |
| --- | --- | --- | --- |
| Choice service | service | `crates/activity/plugins/choice/src/service/people.rs`, `crates/activity/plugins/choice/src/service/answer.rs` | yes |
| `GET /api/v1/activity_choice/choices/{id}/people`, `PUT /people/answers` and `GET /export` | API endpoints | `crates/activity/plugins/choice/src/http/mod.rs` | yes |
| `AnswersPage`, `Answers` | web components | `crates/activity/plugins/choice/web/src` | yes |

## Tests

| Test | Covers | Location | Result |
| --- | --- | --- | --- |
| Finding people by what they chose, choosing for them and the file | RN-256, RN-257 | `crates/activity/plugins/choice/tests/integration/others.rs` | passing |
| Everybody gets a place, or nobody | RN-254, RN-257 | `crates/activity/plugins/choice/tests/integration/places.rs` | passing |
| A teacher sees who is missing and chooses for them | RN-256, RN-257 | `web/tests/e2e/choice.spec.ts` | passing |
