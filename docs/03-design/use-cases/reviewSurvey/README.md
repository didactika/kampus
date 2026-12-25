---
id: UC-071
name: reviewSurvey
title: Read the results of a survey
status: accepted
origin: requirements
sourceOfTruth: model
---

# UC-071 Read the results of a survey — design realization

| Overview | Requirements | Analysis | Design | Implementation | Tests |
| --- | --- | --- | --- | --- | --- |
| [Use cases](../../../01-requirements/use-case-overview.svg) | [Requirements](../../../01-requirements/use-cases/reviewSurvey/README.md) | [Analysis](../../../02-analysis/use-cases/reviewSurvey/README.md) | **Design** | [Implementation](../../../04-implementation/use-cases/reviewSurvey/README.md) | [Tests](../../../04-implementation/use-cases/reviewSurvey/README.md#tests) |

Analysis: [README](../../../02-analysis/use-cases/reviewSurvey/README.md)

## Elements

| Design element | Kind | Code target |
| --- | --- | --- |
| Survey service | service | `crates/activity/plugins/survey/src/service/results.rs`, `crates/activity/plugins/survey/src/service/responses.rs`, `crates/activity/plugins/survey/src/service/people.rs`, `crates/activity/plugins/survey/src/service/remind.rs` |
| `GET /api/v1/activity_survey/surveys/{id}/results`, `/participation`, `/people`, `/responses` and `/export`, and `POST /reminders` | API endpoints | `crates/activity/plugins/survey/src/http/responses.rs` |
| `ResultsPage`, `ResponsesPage` | web components | `crates/activity/plugins/survey/web/src` |

## Sequence

![Sequence](./sequence.svg)

## Data touched

| Table or entity | Operation |
| --- | --- |
| activity_survey.response, answer | select, delete |
| activity_survey.participation | select, update |
| activity_survey.survey | update, when a reminder is sent |
| enrol, access, users, notify | through their services |
