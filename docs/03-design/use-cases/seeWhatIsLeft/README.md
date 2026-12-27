---
id: UC-105
name: seeWhatIsLeft
title: See what is left to do
status: accepted
origin: requirements
sourceOfTruth: model
---

# UC-105 See what is left to do — design realization

| Overview | Requirements | Analysis | Design | Implementation | Tests |
| --- | --- | --- | --- | --- | --- |
| [Use cases](../../../01-requirements/use-case-overview.svg) | [Requirements](../../../01-requirements/use-cases/seeWhatIsLeft/README.md) | [Analysis](../../../02-analysis/use-cases/seeWhatIsLeft/README.md) | **Design** | [Implementation](../../../04-implementation/use-cases/seeWhatIsLeft/README.md) | [Tests](../../../04-implementation/use-cases/seeWhatIsLeft/README.md#tests) |

Analysis: [README](../../../02-analysis/use-cases/seeWhatIsLeft/README.md)

## Elements

| Design element | Kind | Code target |
| --- | --- | --- |
| `Progress::unfinished` | service | `crates/progress/src/service/unfinished.rs` |
| `Activities::openable_among` | service | `crates/activities/src/service/dates.rs` |
| `GET /api/v1/progress/unfinished` | API endpoint | `crates/progress/src/http/mod.rs` |
| Left to do | widget | `crates/widget/plugins/unfinished` |

## Sequence

![Sequence](./sequence.svg)

## Data touched

| Table or entity | Operation |
| --- | --- |
| progress.rule | select |
| progress.activity_state | select |
| activities.course_module, exception | select |
