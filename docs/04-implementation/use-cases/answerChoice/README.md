---
id: UC-066
name: answerChoice
title: Answer a choice
status: accepted
origin: requirements
sourceOfTruth: model
---

# UC-066 Answer a choice — implementation

| Overview | Requirements | Analysis | Design | Implementation | Tests |
| --- | --- | --- | --- | --- | --- |
| [Use cases](../../../01-requirements/use-case-overview.svg) | [Requirements](../../../01-requirements/use-cases/answerChoice/README.md) | [Analysis](../../../02-analysis/use-cases/answerChoice/README.md) | [Design](../../../03-design/use-cases/answerChoice/README.md) | **Implementation** | [Tests](../../../04-implementation/use-cases/answerChoice/README.md#tests) |

Design: [README](../../../03-design/use-cases/answerChoice/README.md)

## Code

| Element | Kind | Location | Verified |
| --- | --- | --- | --- |
| Choice service | service | `crates/activity/plugins/choice/src/service/answer.rs`, `crates/activity/plugins/choice/src/service/read.rs` | yes |
| `GET /api/v1/activity_choice/choices/{id}` and `PUT /answer` | API endpoints | `crates/activity/plugins/choice/src/http/mod.rs` | yes |
| `ChoiceView`, `Options` | web components | `crates/activity/plugins/choice/web/src` | yes |

## Tests

| Test | Covers | Location | Result |
| --- | --- | --- | --- |
| Choosing, changing, taking back and the dates | RN-252, RN-253 | `crates/activity/plugins/choice/tests/integration/answering.rs` | passing |
| Places when people choose at once | RN-254 | `crates/activity/plugins/choice/tests/integration/places.rs` | passing |
| When the results and the names are seen | RN-255, RN-256 | `crates/activity/plugins/choice/tests/integration/results.rs` | passing |
| A learner answers, changes the answer and sees the results | RN-253, RN-255 | `web/tests/e2e/choice.spec.ts` | passing |
