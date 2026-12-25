---
id: UC-080
name: handInAssignment
title: Hand in an assignment
status: accepted
origin: requirements
sourceOfTruth: model
---

# UC-080 Hand in an assignment — analysis realization

| Overview | Requirements | Analysis | Design | Implementation | Tests |
| --- | --- | --- | --- | --- | --- |
| [Use cases](../../../01-requirements/use-case-overview.svg) | [Requirements](../../../01-requirements/use-cases/handInAssignment/README.md) | **Analysis** | [Design](../../../03-design/use-cases/handInAssignment/README.md) | [Implementation](../../../04-implementation/use-cases/handInAssignment/README.md) | [Tests](../../../04-implementation/use-cases/handInAssignment/README.md#tests) |

Requirements: [README](../../../01-requirements/use-cases/handInAssignment/README.md)

## Participating classes

| Class | Stereotype | Responsibility |
| --- | --- | --- |
| Page of the assignment, `/assignments/{id}` | boundary | Show what is asked for and collect the work |
| Assignment service | control | Apply RN-280 to RN-284 and RN-289 to RN-292 |
| Work, file, history | entity | Persisted state |

## Collaboration

![Collaboration](./collaboration.svg)

## Notes

To save and to hand in are one operation, so what work needs is checked in one place. The changes of the work of one person go one after another, and the same work sent twice is handed in once.
