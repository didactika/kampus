---
id: UC-102
name: writeToReport
title: Write to the people of a report
status: accepted
origin: requirements
sourceOfTruth: model
---

# UC-102 Write to the people of a report — analysis realization

| Overview | Requirements | Analysis | Design | Implementation | Tests |
| --- | --- | --- | --- | --- | --- |
| [Use cases](../../../01-requirements/use-case-overview.svg) | [Requirements](../../../01-requirements/use-cases/writeToReport/README.md) | **Analysis** | [Design](../../../03-design/use-cases/writeToReport/README.md) | [Implementation](../../../04-implementation/use-cases/writeToReport/README.md) | [Tests](../../../04-implementation/use-cases/writeToReport/README.md#tests) |

Requirements: [README](../../../01-requirements/use-cases/writeToReport/README.md)

## Participating classes

| Class | Stereotype | Responsibility |
| --- | --- | --- |
| Page of a report | boundary | Take the message and tell to how many it was sent |
| Reports service | control | Read again who is in the report |
| Notify service | control | Decide whom the message reaches and write it in the conversation of each |
| Conversation, Message | entity | What each person receives |

## Collaboration

![Collaboration](./collaboration.svg)

## Notes

The page sends the choices of the report and never a list of people, so nobody writes to someone the report does not tell them of. What is written is all that is sent: neither the message, nor its notification, nor anything the API gives to whoever receives it names the report.
