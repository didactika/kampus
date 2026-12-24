---
id: UC-063
name: readFolder
title: Read a folder, or take it whole
status: accepted
origin: requirements
sourceOfTruth: model
---

# UC-063 Read a folder, or take it whole — analysis realization

| Overview | Requirements | Analysis | Design | Implementation | Tests |
| --- | --- | --- | --- | --- | --- |
| [Use cases](../../../01-requirements/use-case-overview.svg) | [Requirements](../../../01-requirements/use-cases/readFolder/README.md) | **Analysis** | [Design](../../../03-design/use-cases/readFolder/README.md) | [Implementation](../../../04-implementation/use-cases/readFolder/README.md) | [Tests](../../../04-implementation/use-cases/readFolder/README.md#tests) |

Requirements: [README](../../../01-requirements/use-cases/readFolder/README.md)

## Participating classes

| Class | Stereotype | Responsibility |
| --- | --- | --- |
| Page of the folder, `/folders/{id}` | boundary | Show the tree and send the files |
| Folder service | control | Apply RN-245 and RN-248 |
| Folder entry | entity | Read state |

## Collaboration

![Collaboration](./collaboration.svg)

## Notes

The ZIP is never whole in memory nor on a disk of the server: each file is read from the store and written to the answer.
