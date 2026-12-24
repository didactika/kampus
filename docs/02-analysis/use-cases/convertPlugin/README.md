---
id: UC-066
name: convertPlugin
title: Convert a plugin of another platform
status: accepted
origin: requirements
sourceOfTruth: model
---

# UC-066 Convert a plugin of another platform — analysis realization

| Overview | Requirements | Analysis | Design | Implementation | Tests |
| --- | --- | --- | --- | --- | --- |
| [Use cases](../../../01-requirements/use-case-overview.svg) | [Requirements](../../../01-requirements/use-cases/convertPlugin/README.md) | **Analysis** | [Design](../../../03-design/use-cases/convertPlugin/README.md) | [Implementation](../../../04-implementation/use-cases/convertPlugin/README.md) | [Tests](../../../04-implementation/use-cases/convertPlugin/README.md#tests) |

Requirements: [README](../../../01-requirements/use-cases/convertPlugin/README.md)

## Participating classes

| Class | Stereotype | Responsibility |
| --- | --- | --- |
| Commands of the converter | boundary | Take the request, and say the result or one sentence of failure |
| Analysis | control | Say what the plugin holds and what each thing is in Kampus |
| Conversion | control | Translate the declarations and the certain functions, and write the plugin |
| Work | control | Try an answer and keep only what passes |
| Source of the plugin | entity | The files that were read, never run |
| Plugin in terms of Kampus | entity | Tables, permissions, settings, texts, functions and notes |
| Table of equivalences | entity | What each thing of the other platform is in Kampus |
| Report | entity | What is ready, what is lost and what is left |

## Collaboration

![Collaboration](./collaboration.svg)

## Notes

The converter is apart from the campus: it has no account, no database and no network, and what it writes is read by a person before any campus has it.
