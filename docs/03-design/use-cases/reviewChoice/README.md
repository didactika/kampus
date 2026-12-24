---
id: UC-067
name: reviewChoice
title: See who chose what
status: accepted
origin: requirements
sourceOfTruth: model
---

# UC-067 See who chose what — design realization

| Overview | Requirements | Analysis | Design | Implementation | Tests |
| --- | --- | --- | --- | --- | --- |
| [Use cases](../../../01-requirements/use-case-overview.svg) | [Requirements](../../../01-requirements/use-cases/reviewChoice/README.md) | [Analysis](../../../02-analysis/use-cases/reviewChoice/README.md) | **Design** | [Implementation](../../../04-implementation/use-cases/reviewChoice/README.md) | [Tests](../../../04-implementation/use-cases/reviewChoice/README.md#tests) |

Analysis: [README](../../../02-analysis/use-cases/reviewChoice/README.md)

## Elements

| Design element | Kind | Code target |
| --- | --- | --- |
| Choice service | service | `crates/activity/plugins/choice/src/service/people.rs`, `crates/activity/plugins/choice/src/service/answer.rs` |
| `GET /api/v1/activity_choice/choices/{id}/people`, `PUT /people/answers` and `GET /export` | API endpoints | `crates/activity/plugins/choice/src/http/mod.rs` |
| `AnswersPage`, `Answers` | web components | `crates/activity/plugins/choice/web/src` |

## Sequence

![Sequence](./sequence.svg)

## Data touched

| Table or entity | Operation |
| --- | --- |
| activity_choice.answer | select, insert, delete |
| enrol, access, users | through their services |
