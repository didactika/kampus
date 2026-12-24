---
id: UC-069
name: answerSurvey
title: Answer a survey
status: accepted
origin: requirements
sourceOfTruth: model
---

# UC-069 Answer a survey — design realization

| Overview | Requirements | Analysis | Design | Implementation | Tests |
| --- | --- | --- | --- | --- | --- |
| [Use cases](../../../01-requirements/use-case-overview.svg) | [Requirements](../../../01-requirements/use-cases/answerSurvey/README.md) | [Analysis](../../../02-analysis/use-cases/answerSurvey/README.md) | **Design** | [Implementation](../../../04-implementation/use-cases/answerSurvey/README.md) | [Tests](../../../04-implementation/use-cases/answerSurvey/README.md#tests) |

Analysis: [README](../../../02-analysis/use-cases/answerSurvey/README.md)

## Elements

| Design element | Kind | Code target |
| --- | --- | --- |
| Survey service | service | `crates/activity/plugins/survey/src/service/respond.rs`, `crates/activity/plugins/survey/src/service/rules.rs`, `crates/activity/plugins/survey/src/service/read.rs` |
| `GET /api/v1/activity_survey/surveys/{id}`, `PUT /draft` and `POST /responses` | API endpoints | `crates/activity/plugins/survey/src/http/answering.rs` |
| `SurveyView`, `Form`, `Field` | web components | `crates/activity/plugins/survey/web/src` |

## Sequence

![Sequence](./sequence.svg)

## Data touched

| Table or entity | Operation |
| --- | --- |
| activity_survey.survey | select for share |
| activity_survey.response, answer | insert, delete |
| activity_survey.participation | insert, update |
| activity_survey.draft | insert, update, delete |
| progress.module_state | through the progress service |
