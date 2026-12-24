---
id: UC-069
name: answerSurvey
title: Answer a survey
status: accepted
origin: requirements
sourceOfTruth: model
---

# UC-069 Answer a survey — implementation

| Overview | Requirements | Analysis | Design | Implementation | Tests |
| --- | --- | --- | --- | --- | --- |
| [Use cases](../../../01-requirements/use-case-overview.svg) | [Requirements](../../../01-requirements/use-cases/answerSurvey/README.md) | [Analysis](../../../02-analysis/use-cases/answerSurvey/README.md) | [Design](../../../03-design/use-cases/answerSurvey/README.md) | **Implementation** | [Tests](../../../04-implementation/use-cases/answerSurvey/README.md#tests) |

Design: [README](../../../03-design/use-cases/answerSurvey/README.md)

## Code

| Element | Kind | Location | Verified |
| --- | --- | --- | --- |
| Survey service | service | `crates/activity/plugins/survey/src/service/respond.rs`, `crates/activity/plugins/survey/src/service/rules.rs`, `crates/activity/plugins/survey/src/service/read.rs` | yes |
| `GET /api/v1/activity_survey/surveys/{id}`, `PUT /draft` and `POST /responses` | API endpoints | `crates/activity/plugins/survey/src/http/answering.rs` | yes |
| `SurveyView`, `Form`, `Field` | web components | `crates/activity/plugins/survey/web/src` | yes |

## Tests

| Test | Covers | Location | Result |
| --- | --- | --- | --- |
| What was asked is kept, and each answer is checked | RN-260, RN-263 | `crates/activity/plugins/survey/tests/integration/answering.rs` | passing |
| An anonymous response is of nobody | RN-262 | `crates/activity/plugins/survey/tests/integration/answering.rs` | passing |
| A learner answers by steps and what they write is kept | RN-260, RN-264 | `web/tests/e2e/survey.spec.ts` | passing |
