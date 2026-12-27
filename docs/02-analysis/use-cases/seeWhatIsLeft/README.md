---
id: UC-105
name: seeWhatIsLeft
title: See what is left to do
status: accepted
origin: requirements
sourceOfTruth: model
---

# UC-105 See what is left to do — analysis realization

| Overview | Requirements | Analysis | Design | Implementation | Tests |
| --- | --- | --- | --- | --- | --- |
| [Use cases](../../../01-requirements/use-case-overview.svg) | [Requirements](../../../01-requirements/use-cases/seeWhatIsLeft/README.md) | **Analysis** | [Design](../../../03-design/use-cases/seeWhatIsLeft/README.md) | [Implementation](../../../04-implementation/use-cases/seeWhatIsLeft/README.md) | [Tests](../../../04-implementation/use-cases/seeWhatIsLeft/README.md#tests) |

Requirements: [README](../../../01-requirements/use-cases/seeWhatIsLeft/README.md)

## Participating classes

| Class | Stereotype | Responsibility |
| --- | --- | --- |
| Home, page of the course | boundary | List what is left, with the way to each |
| Progress service | control | Find what asks for something and is not done |
| Activities service | control | Say what the person may open now and until when |
| Activity progress | entity | Where the person stands in each |

## Collaboration

![Collaboration](./collaboration.svg)

## Notes

The dates ahead tell what comes, done or not and of whatever kind; this tells what waits for the person, with a date or without one. What cannot be done now is not in it, so everything it lists can be opened.
