---
id: UC-065
name: allowEmbeddedSites
title: Choose the sites links may show inside a page
status: accepted
origin: requirements
sourceOfTruth: model
---

# UC-065 Choose the sites links may show inside a page — analysis realization

| Overview | Requirements | Analysis | Design | Implementation | Tests |
| --- | --- | --- | --- | --- | --- |
| [Use cases](../../../01-requirements/use-case-overview.svg) | [Requirements](../../../01-requirements/use-cases/allowEmbeddedSites/README.md) | **Analysis** | [Design](../../../03-design/use-cases/allowEmbeddedSites/README.md) | [Implementation](../../../04-implementation/use-cases/allowEmbeddedSites/README.md) | [Tests](../../../04-implementation/use-cases/allowEmbeddedSites/README.md#tests) |

Requirements: [README](../../../01-requirements/use-cases/allowEmbeddedSites/README.md)

## Participating classes

| Class | Stereotype | Responsibility |
| --- | --- | --- |
| Settings of the campus | boundary | Collect the list |
| Settings service | control | Keep the value |
| Setting value | entity | Persisted state |

## Collaboration

![Collaboration](./collaboration.svg)

## Notes

It is one more setting of a campus: its screen, its permission and its history are those of any other.
