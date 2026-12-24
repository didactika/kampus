---
id: UC-064
name: openLink
title: Open a link of a course
status: accepted
origin: requirements
sourceOfTruth: model
---

# UC-064 Open a link of a course — design realization

| Overview | Requirements | Analysis | Design | Implementation | Tests |
| --- | --- | --- | --- | --- | --- |
| [Use cases](../../../01-requirements/use-case-overview.svg) | [Requirements](../../../01-requirements/use-cases/openLink/README.md) | [Analysis](../../../02-analysis/use-cases/openLink/README.md) | **Design** | [Implementation](../../../04-implementation/use-cases/openLink/README.md) | [Tests](../../../04-implementation/use-cases/openLink/README.md#tests) |

Analysis: [README](../../../02-analysis/use-cases/openLink/README.md)

## Elements

| Design element | Kind | Code target |
| --- | --- | --- |
| Link service | service | `crates/activity/plugins/link/src/service` |
| `GET /api/v1/activity_link/links/{id}` and `/frame` | API endpoints | `crates/activity/plugins/link/src/http/mod.rs` |
| `LinkView` | web component | `crates/activity/plugins/link/web/src` |

## Sequence

![Sequence](./sequence.svg)

## Data touched

| Table or entity | Operation |
| --- | --- |
| activities.course_module, module_setting | select |
| settings.value | select |
