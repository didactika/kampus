---
id: UC-120
name: writeQuestion
title: Write a question
status: accepted
origin: requirements
sourceOfTruth: model
---

# UC-120 Write a question — analysis realization

| Overview | Requirements | Analysis | Design | Implementation | Tests |
| --- | --- | --- | --- | --- | --- |
| [Use cases](../../../01-requirements/use-case-overview.svg) | [Requirements](../../../01-requirements/use-cases/writeQuestion/README.md) | **Analysis** | [Design](../../../03-design/use-cases/writeQuestion/README.md) | [Implementation](../../../04-implementation/use-cases/writeQuestion/README.md) | [Tests](../../../04-implementation/use-cases/writeQuestion/README.md#tests) |

Requirements: [README](../../../01-requirements/use-cases/writeQuestion/README.md)

## Participating classes

| Class | Stereotype | Responsibility |
| --- | --- | --- |
| Page of a question | boundary | Ask for what every question has and give the place to the editor of its type |
| Question bank service | control | Decide who writes, keep the versions, the texts and their files |
| Type of question | control | Check what it keeps, say its parts and grade an answer |
| Question, Question version | entity | What is asked, each time it was changed |
| File | entity | What its texts name |

## Collaboration

![Collaboration](./collaboration.svg)

## Notes

The type is asked about data and nothing else: it does not know who writes, where the question is or who will answer it. Trying a question goes the same way as answering it, so what is seen then is what people will see.
