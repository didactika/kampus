---
id: UC-071
name: reviewSurvey
title: Read the results of a survey
status: accepted
origin: requirements
sourceOfTruth: model
---

# UC-071 Read the results of a survey — implementation

| Overview | Requirements | Analysis | Design | Implementation | Tests |
| --- | --- | --- | --- | --- | --- |
| [Use cases](../../../01-requirements/use-case-overview.svg) | [Requirements](../../../01-requirements/use-cases/reviewSurvey/README.md) | [Analysis](../../../02-analysis/use-cases/reviewSurvey/README.md) | [Design](../../../03-design/use-cases/reviewSurvey/README.md) | **Implementation** | [Tests](../../../04-implementation/use-cases/reviewSurvey/README.md#tests) |

Design: [README](../../../03-design/use-cases/reviewSurvey/README.md)

## Code

| Element | Kind | Location | Verified |
| --- | --- | --- | --- |
| Survey service | service | `crates/activity/plugins/survey/src/service/results.rs`, `crates/activity/plugins/survey/src/service/responses.rs`, `crates/activity/plugins/survey/src/service/people.rs`, `crates/activity/plugins/survey/src/service/remind.rs` | yes |
| `GET /api/v1/activity_survey/surveys/{id}/results`, `/participation`, `/people`, `/responses` and `/export`, and `POST /reminders` | API endpoints | `crates/activity/plugins/survey/src/http/responses.rs` | yes |
| `ResultsPage`, `ResponsesPage` | web components | `crates/activity/plugins/survey/web/src` | yes |

## Tests

| Test | Covers | Location | Result |
| --- | --- | --- | --- |
| The results with and without names, by group, and the file | RN-266 to RN-268 | `crates/activity/plugins/survey/tests/integration/results.rs` | passing |
| Those who are missing are told once | RN-269 | `crates/activity/plugins/survey/tests/integration/reminders.rs` | passing |
| A teacher reads the results and reminds those who are missing | RN-266, RN-269 | `web/tests/e2e/survey.spec.ts` | passing |
