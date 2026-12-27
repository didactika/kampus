---
id: UC-074
name: answerDiscussion
title: Answer in a discussion
status: accepted
origin: requirements
sourceOfTruth: model
---

# UC-074 Answer in a discussion — analysis realization

| Overview | Requirements | Analysis | Design | Implementation | Tests |
| --- | --- | --- | --- | --- | --- |
| [Use cases](../../../01-requirements/use-case-overview.svg) | [Requirements](../../../01-requirements/use-cases/answerDiscussion/README.md) | **Analysis** | [Design](../../../03-design/use-cases/answerDiscussion/README.md) | [Implementation](../../../04-implementation/use-cases/answerDiscussion/README.md) | [Tests](../../../04-implementation/use-cases/answerDiscussion/README.md#tests) |

Requirements: [README](../../../01-requirements/use-cases/answerDiscussion/README.md)

## Participating classes

| Class | Stereotype | Responsibility |
| --- | --- | --- |
| Page of a discussion | boundary | Collect the answer under what it answers |
| Forum service | control | Apply RN-342, RN-343, RN-345 to RN-347, RN-350 and RN-351 |
| Discussion, message, participation | entity | Persisted state |

## Collaboration

![Collaboration](./collaboration.svg)

## Notes

The row of the discussion gives the number and is held until the message is kept, so what a person has read never passes over one that was being written.
