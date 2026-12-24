---
id: UC-071
name: reviewSurvey
title: Read the results of a survey
status: accepted
origin: requirements
sourceOfTruth: model
---

# UC-071 Read the results of a survey — analysis realization

| Overview | Requirements | Analysis | Design | Implementation | Tests |
| --- | --- | --- | --- | --- | --- |
| [Use cases](../../../01-requirements/use-case-overview.svg) | [Requirements](../../../01-requirements/use-cases/reviewSurvey/README.md) | **Analysis** | [Design](../../../03-design/use-cases/reviewSurvey/README.md) | [Implementation](../../../04-implementation/use-cases/reviewSurvey/README.md) | [Tests](../../../04-implementation/use-cases/reviewSurvey/README.md#tests) |

Requirements: [README](../../../01-requirements/use-cases/reviewSurvey/README.md)

## Participating classes

| Class | Stereotype | Responsibility |
| --- | --- | --- |
| Pages of the results and of the responses, `/surveys/{id}/results` | boundary | Show what was answered and collect the reminder |
| Survey service | control | Apply RN-266 to RN-269 |
| Response, answer, participation | entity | Persisted state |

## Collaboration

![Collaboration](./collaboration.svg)

## Notes

Everything is added up by the database, so the answers of twenty thousand people are not read to draw a bar.
