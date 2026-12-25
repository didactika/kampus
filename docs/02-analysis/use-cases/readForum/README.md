---
id: UC-072
name: readForum
title: Read a forum
status: accepted
origin: requirements
sourceOfTruth: model
---

# UC-072 Read a forum — analysis realization

| Overview | Requirements | Analysis | Design | Implementation | Tests |
| --- | --- | --- | --- | --- | --- |
| [Use cases](../../../01-requirements/use-case-overview.svg) | [Requirements](../../../01-requirements/use-cases/readForum/README.md) | **Analysis** | [Design](../../../03-design/use-cases/readForum/README.md) | [Implementation](../../../04-implementation/use-cases/readForum/README.md) | [Tests](../../../04-implementation/use-cases/readForum/README.md#tests) |

Requirements: [README](../../../01-requirements/use-cases/readForum/README.md)

## Participating classes

| Class | Stereotype | Responsibility |
| --- | --- | --- |
| Pages of the forum and of a discussion | boundary | Show what there is and tell what was shown |
| Forum service | control | Apply RN-340 to RN-344 and RN-349 |
| Discussion, message, reading | entity | Persisted state |

## Collaboration

![Collaboration](./collaboration.svg)

## Notes

The page tells what it showed, and the service decides up to where it is read, so whoever starts at the end does not lose the beginning.
