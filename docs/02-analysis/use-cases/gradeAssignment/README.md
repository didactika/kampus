---
id: UC-081
name: gradeAssignment
title: Grade an assignment
status: accepted
origin: requirements
sourceOfTruth: model
---

# UC-081 Grade an assignment — analysis realization

| Overview | Requirements | Analysis | Design | Implementation | Tests |
| --- | --- | --- | --- | --- | --- |
| [Use cases](../../../01-requirements/use-case-overview.svg) | [Requirements](../../../01-requirements/use-cases/gradeAssignment/README.md) | **Analysis** | [Design](../../../03-design/use-cases/gradeAssignment/README.md) | [Implementation](../../../04-implementation/use-cases/gradeAssignment/README.md) | [Tests](../../../04-implementation/use-cases/gradeAssignment/README.md#tests) |

Requirements: [README](../../../01-requirements/use-cases/gradeAssignment/README.md)

## Participating classes

| Class | Stereotype | Responsibility |
| --- | --- | --- |
| Submissions of the assignment, `/assignments/{id}/submissions` | boundary | List the people and show the work of each |
| Assignment service | control | Apply RN-285 to RN-291 |
| Records service | control | Keep the grade that counts |
| Work, grade, history | entity | Persisted state |

## Collaboration

![Collaboration](./collaboration.svg)

## Notes

The grade is written here and in the gradebook in one transaction, so they never say different things by accident. When a teacher overrides it in the gradebook, the page of the work says what counts.
