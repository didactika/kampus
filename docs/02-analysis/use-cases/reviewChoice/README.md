---
id: UC-067
name: reviewChoice
title: See who chose what
status: accepted
origin: requirements
sourceOfTruth: model
---

# UC-067 See who chose what — analysis realization

| Overview | Requirements | Analysis | Design | Implementation | Tests |
| --- | --- | --- | --- | --- | --- |
| [Use cases](../../../01-requirements/use-case-overview.svg) | [Requirements](../../../01-requirements/use-cases/reviewChoice/README.md) | **Analysis** | [Design](../../../03-design/use-cases/reviewChoice/README.md) | [Implementation](../../../04-implementation/use-cases/reviewChoice/README.md) | [Tests](../../../04-implementation/use-cases/reviewChoice/README.md#tests) |

Requirements: [README](../../../01-requirements/use-cases/reviewChoice/README.md)

## Participating classes

| Class | Stereotype | Responsibility |
| --- | --- | --- |
| Page of the answers, `/choices/{id}/people` | boundary | Show the people and collect what is chosen for them |
| Choice service | control | Apply RN-254, RN-256 and RN-257 |
| Answer | entity | Persisted state |

## Collaboration

![Collaboration](./collaboration.svg)

## Notes

The people come from who takes part in the course and what they may do, by pages, so a course of twenty thousand is read as one of twenty.
