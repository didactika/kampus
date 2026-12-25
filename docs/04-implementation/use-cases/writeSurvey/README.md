---
id: UC-070
name: writeSurvey
title: Write the questions of a survey
status: accepted
origin: requirements
sourceOfTruth: model
---

# UC-070 Write the questions of a survey — implementation

| Overview | Requirements | Analysis | Design | Implementation | Tests |
| --- | --- | --- | --- | --- | --- |
| [Use cases](../../../01-requirements/use-case-overview.svg) | [Requirements](../../../01-requirements/use-cases/writeSurvey/README.md) | [Analysis](../../../02-analysis/use-cases/writeSurvey/README.md) | [Design](../../../03-design/use-cases/writeSurvey/README.md) | **Implementation** | [Tests](../../../04-implementation/use-cases/writeSurvey/README.md#tests) |

Design: [README](../../../03-design/use-cases/writeSurvey/README.md)

## Code

| Element | Kind | Location | Verified |
| --- | --- | --- | --- |
| Survey service | service | `crates/activity/plugins/survey/src/service/questions.rs`, `crates/activity/plugins/survey/src/service/templates.rs` | yes |
| `GET` and `PUT /api/v1/activity_survey/surveys/{id}/questions`, and `/templates` | API endpoints | `crates/activity/plugins/survey/src/http/questions.rs` | yes |
| `QuestionsPage`, `Questions`, `QuestionFields`, `Templates` | web components | `crates/activity/plugins/survey/web/src` | yes |

## Tests

| Test | Covers | Location | Result |
| --- | --- | --- | --- |
| Questions that make no sense, two teachers at once and what has answers | RN-259 to RN-261 | `crates/activity/plugins/survey/tests/integration/questions.rs` | passing |
| Templates of a course and above it | RN-270 | `crates/activity/plugins/survey/tests/integration/templates.rs` | passing |
| A teacher writes questions, one that depends on another, and uses a template | RN-259, RN-260, RN-270 | `web/tests/e2e/survey.spec.ts` | passing |
