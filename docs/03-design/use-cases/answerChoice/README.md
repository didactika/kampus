---
id: UC-067
name: answerChoice
title: Answer a choice
status: accepted
origin: requirements
sourceOfTruth: model
---

# UC-067 Answer a choice — design realization

| Overview | Requirements | Analysis | Design | Implementation | Tests |
| --- | --- | --- | --- | --- | --- |
| [Use cases](../../../01-requirements/use-case-overview.svg) | [Requirements](../../../01-requirements/use-cases/answerChoice/README.md) | [Analysis](../../../02-analysis/use-cases/answerChoice/README.md) | **Design** | [Implementation](../../../04-implementation/use-cases/answerChoice/README.md) | [Tests](../../../04-implementation/use-cases/answerChoice/README.md#tests) |

Analysis: [README](../../../02-analysis/use-cases/answerChoice/README.md)

## Elements

| Design element | Kind | Code target |
| --- | --- | --- |
| Choice service | service | `crates/activity/plugins/choice/src/service/answer.rs`, `crates/activity/plugins/choice/src/service/read.rs` |
| `GET /api/v1/activity_choice/choices/{id}` and `PUT /answer` | API endpoints | `crates/activity/plugins/choice/src/http/mod.rs` |
| `ChoiceView`, `Options` | web components | `crates/activity/plugins/choice/web/src` |

## Sequence

![Sequence](./sequence.svg)

## Data touched

| Table or entity | Operation |
| --- | --- |
| activity_choice.option | select for update |
| activity_choice.answer | insert, delete |
| progress.module_state | through the progress service |
