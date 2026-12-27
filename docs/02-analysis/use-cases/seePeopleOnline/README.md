---
id: UC-104
name: seePeopleOnline
title: See who is in the course now
status: accepted
origin: requirements
sourceOfTruth: model
---

# UC-104 See who is in the course now — analysis realization

| Overview | Requirements | Analysis | Design | Implementation | Tests |
| --- | --- | --- | --- | --- | --- |
| [Use cases](../../../01-requirements/use-case-overview.svg) | [Requirements](../../../01-requirements/use-cases/seePeopleOnline/README.md) | **Analysis** | [Design](../../../03-design/use-cases/seePeopleOnline/README.md) | [Implementation](../../../04-implementation/use-cases/seePeopleOnline/README.md) | [Tests](../../../04-implementation/use-cases/seePeopleOnline/README.md#tests) |

Requirements: [README](../../../01-requirements/use-cases/seePeopleOnline/README.md)

## Participating classes

| Class | Stereotype | Responsibility |
| --- | --- | --- |
| Page of the course | boundary | Show who is there to whoever may see the people |
| Activities service | control | Find who came in within some minutes and leave out whom the rules say |
| Last visit | entity | When each person was last in the course |
| Preference | entity | Whether the person is shown |

## Collaboration

![Collaboration](./collaboration.svg)

## Notes

Nothing new is kept to know who is online: the last visit of each person is already there. Whoever may see the people of the course may see who is in it, so there is no permission more to give.
