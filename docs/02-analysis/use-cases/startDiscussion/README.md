---
id: UC-073
name: startDiscussion
title: Start a discussion
status: accepted
origin: requirements
sourceOfTruth: model
---

# UC-073 Start a discussion — analysis realization

| Overview | Requirements | Analysis | Design | Implementation | Tests |
| --- | --- | --- | --- | --- | --- |
| [Use cases](../../../01-requirements/use-case-overview.svg) | [Requirements](../../../01-requirements/use-cases/startDiscussion/README.md) | **Analysis** | [Design](../../../03-design/use-cases/startDiscussion/README.md) | [Implementation](../../../04-implementation/use-cases/startDiscussion/README.md) | [Tests](../../../04-implementation/use-cases/startDiscussion/README.md#tests) |

Requirements: [README](../../../01-requirements/use-cases/startDiscussion/README.md)

## Participating classes

| Class | Stereotype | Responsibility |
| --- | --- | --- |
| Page of the forum | boundary | Collect the discussion and for whom it is |
| Forum service | control | Apply RN-340, RN-341, RN-347, RN-350 and RN-351 |
| Discussion, message, participation | entity | Persisted state |

## Collaboration

![Collaboration](./collaboration.svg)

## Notes

What a person may do once, or some times, is checked while nothing else of theirs is written in the forum, so pressing twice does not pass a limit.
