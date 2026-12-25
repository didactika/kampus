---
id: UC-100
name: readReport
title: Read a report
status: accepted
origin: requirements
sourceOfTruth: model
---

# UC-100 Read a report — analysis realization

| Overview | Requirements | Analysis | Design | Implementation | Tests |
| --- | --- | --- | --- | --- | --- |
| [Use cases](../../../01-requirements/use-case-overview.svg) | [Requirements](../../../01-requirements/use-cases/readReport/README.md) | **Analysis** | [Design](../../../03-design/use-cases/readReport/README.md) | [Implementation](../../../04-implementation/use-cases/readReport/README.md) | [Tests](../../../04-implementation/use-cases/readReport/README.md#tests) |

Requirements: [README](../../../01-requirements/use-cases/readReport/README.md)

## Participating classes

| Class | Stereotype | Responsibility |
| --- | --- | --- |
| Page of the reports | boundary | Offer the reports of a place and draw any of them from what it declares |
| Reports service | control | Find the report, check who reads it and whom it may tell of, and what it is narrowed by |
| Module that declares the report | control | Read its own data a page at a time |
| Visit, progress, account, enrolment, quota | entity | What the reports tell |

## Collaboration

![Collaboration](./collaboration.svg)

## Notes

The page knows no report: it draws columns and filters by what they hold, so a module adds a report without a line in the client. The report is asked with the people it may tell of, which are found once and in one place, so no report can forget them.
