---
id: UC-062
name: manageFolder
title: Keep the files of a folder
status: accepted
origin: requirements
sourceOfTruth: model
---

# UC-062 Keep the files of a folder — analysis realization

| Overview | Requirements | Analysis | Design | Implementation | Tests |
| --- | --- | --- | --- | --- | --- |
| [Use cases](../../../01-requirements/use-case-overview.svg) | [Requirements](../../../01-requirements/use-cases/manageFolder/README.md) | **Analysis** | [Design](../../../03-design/use-cases/manageFolder/README.md) | [Implementation](../../../04-implementation/use-cases/manageFolder/README.md) | [Tests](../../../04-implementation/use-cases/manageFolder/README.md#tests) |

Requirements: [README](../../../01-requirements/use-cases/manageFolder/README.md)

## Participating classes

| Class | Stereotype | Responsibility |
| --- | --- | --- |
| Page of the folder, `/folders/{id}/entries` | boundary | Collect the request |
| Folder service | control | Apply RN-245 to RN-247 |
| Folder entry | entity | Persisted state |

## Collaboration

![Collaboration](./collaboration.svg)

## Notes

The changes of one folder go one after another, so two people who keep it at the same time never leave a file without its folder.
