---
id: UC-121
name: arrangeQuestionBank
title: Keep a question bank in order
status: accepted
origin: requirements
sourceOfTruth: model
---

# UC-121 Keep a question bank in order — analysis realization

| Overview | Requirements | Analysis | Design | Implementation | Tests |
| --- | --- | --- | --- | --- | --- |
| [Use cases](../../../01-requirements/use-case-overview.svg) | [Requirements](../../../01-requirements/use-cases/arrangeQuestionBank/README.md) | **Analysis** | [Design](../../../03-design/use-cases/arrangeQuestionBank/README.md) | [Implementation](../../../04-implementation/use-cases/arrangeQuestionBank/README.md) | [Tests](../../../04-implementation/use-cases/arrangeQuestionBank/README.md#tests) |

Requirements: [README](../../../01-requirements/use-cases/arrangeQuestionBank/README.md)

## Participating classes

| Class | Stereotype | Responsibility |
| --- | --- | --- |
| Page of a question bank | boundary | Show folders and questions, and act on those chosen |
| Question bank service | control | Decide who reads and who writes, and keep what is asked from being deleted |
| Question folder | entity | Where questions are |
| Question | entity | What a list shows of each |
| Activity that asks it | entity | Why a question stays |

## Collaboration

![Collaboration](./collaboration.svg)

## Notes

What a list shows is kept with the question, so a page reads one table whatever the number of versions. Whatever is done to several questions is one change: all of it is done, or none.
