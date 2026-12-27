---
id: UC-101
name: exportReport
title: Take a report to a file
status: accepted
origin: requirements
sourceOfTruth: model
---

# UC-101 Take a report to a file — analysis realization

| Overview | Requirements | Analysis | Design | Implementation | Tests |
| --- | --- | --- | --- | --- | --- |
| [Use cases](../../../01-requirements/use-case-overview.svg) | [Requirements](../../../01-requirements/use-cases/exportReport/README.md) | **Analysis** | [Design](../../../03-design/use-cases/exportReport/README.md) | [Implementation](../../../04-implementation/use-cases/exportReport/README.md) | [Tests](../../../04-implementation/use-cases/exportReport/README.md#tests) |

Requirements: [README](../../../01-requirements/use-cases/exportReport/README.md)

## Participating classes

| Class | Stereotype | Responsibility |
| --- | --- | --- |
| Page of a report | boundary | Ask for the file and list those of the last days |
| Reports service | control | Note the request, write the file and remove it after a week |
| Module that declares the report | control | Read its own data a page at a time |
| Report export | entity | Who asked, for what, and where it stands |
| File | entity | The file, readable by whoever asked |

## Collaboration

![Collaboration](./collaboration.svg)

## Notes

The request keeps the choices and never the rows: what is written is read when it is written. The file is not a copy for others: whoever asked reads it, while they may still read the report.
