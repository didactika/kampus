---
id: UC-064
name: openLink
title: Open a link of a course
status: accepted
origin: requirements
sourceOfTruth: model
---

# UC-064 Open a link of a course — implementation

| Overview | Requirements | Analysis | Design | Implementation | Tests |
| --- | --- | --- | --- | --- | --- |
| [Use cases](../../../01-requirements/use-case-overview.svg) | [Requirements](../../../01-requirements/use-cases/openLink/README.md) | [Analysis](../../../02-analysis/use-cases/openLink/README.md) | [Design](../../../03-design/use-cases/openLink/README.md) | **Implementation** | [Tests](../../../04-implementation/use-cases/openLink/README.md#tests) |

Design: [README](../../../03-design/use-cases/openLink/README.md)

## Code

| Element | Kind | Location | Verified |
| --- | --- | --- | --- |
| Link service | service | `crates/activity/plugins/link/src/service` | yes |
| `GET /api/v1/activity_link/links/{id}` and `/frame` | API endpoints | `crates/activity/plugins/link/src/http/mod.rs` | yes |
| `LinkView` | web component | `crates/activity/plugins/link/web/src` | yes |

## Tests

| Test | Covers | Location | Result |
| --- | --- | --- | --- |
| The addresses that are taken and those that are not | RN-249 | `crates/activity/plugins/link/tests/unit` | passing |
| A site inside the page, only when the campus allows it | RN-250 | `crates/activity/plugins/link/tests/integration/links.rs` | passing |
| A link is made and opened | RN-249 | `web/tests/e2e/resources.spec.ts` | passing |
