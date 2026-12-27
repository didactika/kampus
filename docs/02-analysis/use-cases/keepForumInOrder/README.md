---
id: UC-075
name: keepForumInOrder
title: Keep a forum in order
status: accepted
origin: requirements
sourceOfTruth: model
---

# UC-075 Keep a forum in order — analysis realization

| Overview | Requirements | Analysis | Design | Implementation | Tests |
| --- | --- | --- | --- | --- | --- |
| [Use cases](../../../01-requirements/use-case-overview.svg) | [Requirements](../../../01-requirements/use-cases/keepForumInOrder/README.md) | **Analysis** | [Design](../../../03-design/use-cases/keepForumInOrder/README.md) | [Implementation](../../../04-implementation/use-cases/keepForumInOrder/README.md) | [Tests](../../../04-implementation/use-cases/keepForumInOrder/README.md#tests) |

Requirements: [README](../../../01-requirements/use-cases/keepForumInOrder/README.md)

## Participating classes

| Class | Stereotype | Responsibility |
| --- | --- | --- |
| Pages of the forum and of a discussion | boundary | Offer what may be done with each |
| Forum service | control | Apply RN-345, RN-347 and RN-348 |
| Discussion, message | entity | Persisted state |

## Collaboration

![Collaboration](./collaboration.svg)

## Notes

Each thing has its own permission, so somebody may keep the list in order without touching what others wrote.
