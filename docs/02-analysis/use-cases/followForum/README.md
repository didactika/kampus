---
id: UC-076
name: followForum
title: Follow a forum
status: accepted
origin: requirements
sourceOfTruth: model
---

# UC-076 Follow a forum — analysis realization

| Overview | Requirements | Analysis | Design | Implementation | Tests |
| --- | --- | --- | --- | --- | --- |
| [Use cases](../../../01-requirements/use-case-overview.svg) | [Requirements](../../../01-requirements/use-cases/followForum/README.md) | **Analysis** | [Design](../../../03-design/use-cases/followForum/README.md) | [Implementation](../../../04-implementation/use-cases/followForum/README.md) | [Tests](../../../04-implementation/use-cases/followForum/README.md#tests) |

Requirements: [README](../../../01-requirements/use-cases/followForum/README.md)

## Participating classes

| Class | Stereotype | Responsibility |
| --- | --- | --- |
| Pages of the forum and of a discussion | boundary | Show and change what the person follows |
| Forum service | control | Apply RN-352 to RN-354 |
| Following, message, reading | entity | Persisted state |

## Collaboration

![Collaboration](./collaboration.svg)

## Notes

Who is told is worked out when the notice goes and not when somebody chooses, so whoever joins the course later is told, and whoever leaves it is not.
