---
id: UC-070
name: writeSurvey
title: Write the questions of a survey
status: accepted
origin: requirements
sourceOfTruth: model
---

# UC-070 Write the questions of a survey — design realization

| Overview | Requirements | Analysis | Design | Implementation | Tests |
| --- | --- | --- | --- | --- | --- |
| [Use cases](../../../01-requirements/use-case-overview.svg) | [Requirements](../../../01-requirements/use-cases/writeSurvey/README.md) | [Analysis](../../../02-analysis/use-cases/writeSurvey/README.md) | **Design** | [Implementation](../../../04-implementation/use-cases/writeSurvey/README.md) | [Tests](../../../04-implementation/use-cases/writeSurvey/README.md#tests) |

Analysis: [README](../../../02-analysis/use-cases/writeSurvey/README.md)

## Elements

| Design element | Kind | Code target |
| --- | --- | --- |
| Survey service | service | `crates/activity/plugins/survey/src/service/questions.rs`, `crates/activity/plugins/survey/src/service/templates.rs` |
| `GET` and `PUT /api/v1/activity_survey/surveys/{id}/questions`, and `/templates` | API endpoints | `crates/activity/plugins/survey/src/http/questions.rs` |
| `QuestionsPage`, `Questions`, `QuestionFields`, `Templates` | web components | `crates/activity/plugins/survey/web/src` |

## Sequence

![Sequence](./sequence.svg)

## Data touched

| Table or entity | Operation |
| --- | --- |
| activity_survey.survey | select for update, update |
| activity_survey.question | insert, update, delete |
| activity_survey.template | select, insert, delete |
| files | through the activities service, for the notes |
