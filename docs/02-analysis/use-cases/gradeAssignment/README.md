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
| Assignment service | control | Apply RN-285 to RN-291 and RN-293 to RN-298 |
| Activities service | control | Keep the dates of one person as their exception |
| Notifications service | control | Tell the author, and whoever grades |
| Records service | control | Keep the grade that counts |
| Work, grade, history | entity | Persisted state |

## Collaboration

![Collaboration](./collaboration.svg)

## Notes

The grade is written here and in the gradebook in one transaction, so they never say different things by accident. When a teacher overrides it in the gradebook, the page of the work says what counts.

Several grades given at once are as many changes, each in its own transaction: a locked grade or one that changed meanwhile is told, and the others stay. The sheet is only another way to write them, so it has no way of its own to save.
