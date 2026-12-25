---
id: UC-070
name: writeSurvey
title: Write the questions of a survey
status: accepted
origin: requirements
sourceOfTruth: model
---

# UC-070 Write the questions of a survey — analysis realization

| Overview | Requirements | Analysis | Design | Implementation | Tests |
| --- | --- | --- | --- | --- | --- |
| [Use cases](../../../01-requirements/use-case-overview.svg) | [Requirements](../../../01-requirements/use-cases/writeSurvey/README.md) | **Analysis** | [Design](../../../03-design/use-cases/writeSurvey/README.md) | [Implementation](../../../04-implementation/use-cases/writeSurvey/README.md) | [Tests](../../../04-implementation/use-cases/writeSurvey/README.md#tests) |

Requirements: [README](../../../01-requirements/use-cases/writeSurvey/README.md)

## Participating classes

| Class | Stereotype | Responsibility |
| --- | --- | --- |
| Page of the questions, `/surveys/{id}/questions` | boundary | Show the questions and collect the changes |
| Survey service | control | Apply RN-259 to RN-261 and RN-270 |
| Question, template | entity | Persisted state |

## Collaboration

![Collaboration](./collaboration.svg)

## Notes

The questions go all together: moving one, or making it depend on another, only makes sense with the rest, and one save is one version.
