---
id: UC-064
name: openLink
title: Open a link of a course
status: accepted
origin: requirements
sourceOfTruth: model
---

# UC-064 Open a link of a course — analysis realization

| Overview | Requirements | Analysis | Design | Implementation | Tests |
| --- | --- | --- | --- | --- | --- |
| [Use cases](../../../01-requirements/use-case-overview.svg) | [Requirements](../../../01-requirements/use-cases/openLink/README.md) | **Analysis** | [Design](../../../03-design/use-cases/openLink/README.md) | [Implementation](../../../04-implementation/use-cases/openLink/README.md) | [Tests](../../../04-implementation/use-cases/openLink/README.md#tests) |

Requirements: [README](../../../01-requirements/use-cases/openLink/README.md)

## Participating classes

| Class | Stereotype | Responsibility |
| --- | --- | --- |
| Page of the link, `/links/{id}` | boundary | Show and open the address |
| Link service | control | Apply RN-249 and RN-250 |
| Course module | entity | Settings of the link |

## Collaboration

![Collaboration](./collaboration.svg)

## Notes

The address is checked when it is written and again when it is read, so one that came by an import is never given when it is not safe.
