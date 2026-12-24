---
id: UC-066
name: answerChoice
title: Answer a choice
status: accepted
origin: requirements
sourceOfTruth: model
---

# UC-066 Answer a choice — analysis realization

| Overview | Requirements | Analysis | Design | Implementation | Tests |
| --- | --- | --- | --- | --- | --- |
| [Use cases](../../../01-requirements/use-case-overview.svg) | [Requirements](../../../01-requirements/use-cases/answerChoice/README.md) | **Analysis** | [Design](../../../03-design/use-cases/answerChoice/README.md) | [Implementation](../../../04-implementation/use-cases/answerChoice/README.md) | [Tests](../../../04-implementation/use-cases/answerChoice/README.md#tests) |

Requirements: [README](../../../01-requirements/use-cases/answerChoice/README.md)

## Participating classes

| Class | Stereotype | Responsibility |
| --- | --- | --- |
| Page of the choice, `/choices/{id}` | boundary | Show the options and collect the answer |
| Choice service | control | Apply RN-253 to RN-255 and RN-258 |
| Option, answer | entity | Persisted state |

## Collaboration

![Collaboration](./collaboration.svg)

## Notes

The places are counted with the row of the option locked, so of two people who ask for the last one, the second reads that it is full.
