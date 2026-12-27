---
id: UC-104
name: seePeopleOnline
title: See who is in the course now
status: accepted
origin: requirements
sourceOfTruth: model
---

# UC-104 See who is in the course now — implementation

| Overview | Requirements | Analysis | Design | Implementation | Tests |
| --- | --- | --- | --- | --- | --- |
| [Use cases](../../../01-requirements/use-case-overview.svg) | [Requirements](../../../01-requirements/use-cases/seePeopleOnline/README.md) | [Analysis](../../../02-analysis/use-cases/seePeopleOnline/README.md) | [Design](../../../03-design/use-cases/seePeopleOnline/README.md) | **Implementation** | [Tests](../../../04-implementation/use-cases/seePeopleOnline/README.md#tests) |

Design: [README](../../../03-design/use-cases/seePeopleOnline/README.md)

## Code

| Element | Kind | Location | Verified |
| --- | --- | --- | --- |
| `Activities::online` | service | `crates/activities/src/service/online.rs` | yes |
| `activities.shown_online` | preference | `crates/activities/src/settings/preferences.rs` | yes |
| `GET /api/v1/activities/courses/{id}/online` | API endpoint | `crates/activities/src/http/mod.rs` | yes |
| People online | widget | `crates/widget/plugins/online` | yes |
| Show me among the people online | component | `web/src/features/account/ShownOnline.tsx` | yes |

## Tests

| Test | Covers | Location | Result |
| --- | --- | --- | --- |
| Who is told, to whom and who is left out | RN-337, A1, A2, A3, A4 | `crates/server/tests/integration/widgets.rs` | passing |
| The card, and the choice of the person in their account | main, A1, A3, A4 | `web/tests/e2e/widgets.spec.ts` | passing |
