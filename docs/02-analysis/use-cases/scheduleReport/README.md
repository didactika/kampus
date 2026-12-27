---
id: UC-103
name: scheduleReport
title: Send a report by email each week or month
status: accepted
origin: requirements
sourceOfTruth: model
---

# UC-103 Send a report by email each week or month — analysis realization

| Overview | Requirements | Analysis | Design | Implementation | Tests |
| --- | --- | --- | --- | --- | --- |
| [Use cases](../../../01-requirements/use-case-overview.svg) | [Requirements](../../../01-requirements/use-cases/scheduleReport/README.md) | **Analysis** | [Design](../../../03-design/use-cases/scheduleReport/README.md) | [Implementation](../../../04-implementation/use-cases/scheduleReport/README.md) | [Tests](../../../04-implementation/use-cases/scheduleReport/README.md#tests) |

Requirements: [README](../../../01-requirements/use-cases/scheduleReport/README.md)

## Participating classes

| Class | Stereotype | Responsibility |
| --- | --- | --- |
| Page of a report | boundary | Ask how often and to whom, and list what is arranged |
| Reports service | control | Decide who may receive it, when it goes and who was left out |
| Notify service | control | Tell each person by email and in their notifications |
| Report schedule | entity | What is sent, how often, to whom and when next |
| Report export | entity | The file of each person each time |

## Collaboration

![Collaboration](./collaboration.svg)

## Notes

What is sent is not a copy of what one person read: it is the same file each could have asked for, asked for them on the day. So there is one way to write a file, one rule of who reads it, and nobody receives through somebody else what they may not see.
