---
id: UC-069
name: answerSurvey
title: Answer a survey
status: accepted
origin: requirements
sourceOfTruth: model
---

# UC-069 Answer a survey — analysis realization

| Overview | Requirements | Analysis | Design | Implementation | Tests |
| --- | --- | --- | --- | --- | --- |
| [Use cases](../../../01-requirements/use-case-overview.svg) | [Requirements](../../../01-requirements/use-cases/answerSurvey/README.md) | **Analysis** | [Design](../../../03-design/use-cases/answerSurvey/README.md) | [Implementation](../../../04-implementation/use-cases/answerSurvey/README.md) | [Tests](../../../04-implementation/use-cases/answerSurvey/README.md#tests) |

Requirements: [README](../../../01-requirements/use-cases/answerSurvey/README.md)

## Participating classes

| Class | Stereotype | Responsibility |
| --- | --- | --- |
| Page of the survey, `/surveys/{id}` | boundary | Show the steps and collect the answers |
| Survey service | control | Apply RN-260 to RN-265 |
| Question, response, answer, participation, draft | entity | Persisted state |

## Collaboration

![Collaboration](./collaboration.svg)

## Notes

What is asked is worked out twice with the same rule: in the page, so that a question appears as soon as it has to, and in the service, which keeps only what was asked.
