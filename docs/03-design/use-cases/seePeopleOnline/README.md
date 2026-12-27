---
id: UC-104
name: seePeopleOnline
title: See who is in the course now
status: accepted
origin: requirements
sourceOfTruth: model
---

# UC-104 See who is in the course now — design realization

| Overview | Requirements | Analysis | Design | Implementation | Tests |
| --- | --- | --- | --- | --- | --- |
| [Use cases](../../../01-requirements/use-case-overview.svg) | [Requirements](../../../01-requirements/use-cases/seePeopleOnline/README.md) | [Analysis](../../../02-analysis/use-cases/seePeopleOnline/README.md) | **Design** | [Implementation](../../../04-implementation/use-cases/seePeopleOnline/README.md) | [Tests](../../../04-implementation/use-cases/seePeopleOnline/README.md#tests) |

Analysis: [README](../../../02-analysis/use-cases/seePeopleOnline/README.md)

## Elements

| Design element | Kind | Code target |
| --- | --- | --- |
| `Activities::online` | service | `crates/activities/src/service/online.rs` |
| `activities.shown_online` | preference | `crates/activities/src/settings/preferences.rs` |
| `GET /api/v1/activities/courses/{id}/online` | API endpoint | `crates/activities/src/http/mod.rs` |
| People online | widget | `crates/widget/plugins/online` |
| Show me among the people online | component | `web/src/features/account/ShownOnline.tsx` |

## Sequence

![Sequence](./sequence.svg)

## Data touched

| Table or entity | Operation |
| --- | --- |
| activities.last_visit | select |
| enrol.enrolment | select |
| users.preference | select, insert, update |
