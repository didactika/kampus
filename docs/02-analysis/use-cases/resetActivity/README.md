---
id: UC-061
name: resetActivity
title: Start an activity again
status: accepted
origin: requirements
sourceOfTruth: model
---

# UC-061 Start an activity again — analysis realization

| Overview | Requirements | Analysis | Design | Implementation | Tests |
| --- | --- | --- | --- | --- | --- |
| [Use cases](../../../01-requirements/use-case-overview.svg) | [Requirements](../../../01-requirements/use-cases/resetActivity/README.md) | **Analysis** | [Design](../../../03-design/use-cases/resetActivity/README.md) | [Implementation](../../../04-implementation/use-cases/resetActivity/README.md) | [Tests](../../../04-implementation/use-cases/resetActivity/README.md#tests) |

Requirements: [README](../../../01-requirements/use-cases/resetActivity/README.md)

## Participating classes

| Class | Stereotype | Responsibility |
| --- | --- | --- |
| Course editor, `/course-modules/{id}/reset` | boundary | Collect the request |
| Course module service | control | Apply RN-235 and RN-236 |
| Course module | entity | Persisted state |

## Collaboration

![Collaboration](./collaboration.svg)

## Notes

The type and each module that keeps something about every activity take their part in the transaction of the core (DEC-094).
