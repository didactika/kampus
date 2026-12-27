---
id: UC-105
name: seeWhatIsLeft
title: See what is left to do
status: accepted
origin: requirements
sourceOfTruth: model
---

# UC-105 See what is left to do — implementation

| Overview | Requirements | Analysis | Design | Implementation | Tests |
| --- | --- | --- | --- | --- | --- |
| [Use cases](../../../01-requirements/use-case-overview.svg) | [Requirements](../../../01-requirements/use-cases/seeWhatIsLeft/README.md) | [Analysis](../../../02-analysis/use-cases/seeWhatIsLeft/README.md) | [Design](../../../03-design/use-cases/seeWhatIsLeft/README.md) | **Implementation** | [Tests](../../../04-implementation/use-cases/seeWhatIsLeft/README.md#tests) |

Design: [README](../../../03-design/use-cases/seeWhatIsLeft/README.md)

## Code

| Element | Kind | Location | Verified |
| --- | --- | --- | --- |
| `Progress::unfinished` | service | `crates/progress/src/service/unfinished.rs` | yes |
| `Activities::openable_among` | service | `crates/activities/src/service/dates.rs` | yes |
| `GET /api/v1/progress/unfinished` | API endpoint | `crates/progress/src/http/mod.rs` | yes |
| Left to do | widget | `crates/widget/plugins/unfinished` | yes |

## Tests

| Test | Covers | Location | Result |
| --- | --- | --- | --- |
| What is in it, what is not and in what order | RN-338, A2, A3 | `crates/server/tests/integration/widgets.rs` | passing |
| The card on the home, the way to the activity and that it goes once done | main, A3 | `web/tests/e2e/widgets.spec.ts` | passing |
