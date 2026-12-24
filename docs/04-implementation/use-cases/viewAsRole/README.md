---
id: UC-005
name: viewAsRole
title: View a scope as another role
status: accepted
origin: requirements
sourceOfTruth: model
---

# UC-005 View a scope as another role — implementation

| Overview | Requirements | Analysis | Design | Implementation | Tests |
| --- | --- | --- | --- | --- | --- |
| [Use cases](../../../01-requirements/use-case-overview.svg) | [Requirements](../../../01-requirements/use-cases/viewAsRole/README.md) | [Analysis](../../../02-analysis/use-cases/viewAsRole/README.md) | [Design](../../../03-design/use-cases/viewAsRole/README.md) | **Implementation** | [Tests](../../../04-implementation/use-cases/viewAsRole/README.md#tests) |

Design: [README](../../../03-design/use-cases/viewAsRole/README.md)

## Code

| Element | Kind | Location | Verified |
| --- | --- | --- | --- |
| View-as service | service | `crates/access/src/service/view_as.rs` | yes |
| Actor of a session that views as a role | HTTP layer | `crates/identity/src/http/mod.rs` | yes |
| Refusal of every change while viewing | HTTP layer | `crates/server/src/http/viewing.rs` | yes |
| Bar of the view, dialog that starts it | client | `web/src/features/view-as/` | yes |
| `/api/v1/access/view-as`, `/api/v1/access/scopes/{scope_id}/view-as` | API endpoints | `crates/access/src/http/view_as.rs` | yes |
| `access.view_as_session` | table | `crates/access/src/db/steps.rs` | yes |

## Tests

| Test | Covers | Location | Result |
| --- | --- | --- | --- |
| Integration tests of the module | RN-018, RN-019 | `crates/access/tests/integration/rules.rs` | done |
| Every route of the API, seen as another role | RN-018 | `crates/server/tests/integration/viewing.rs` | done |
| The content of a course and its files, seen as a learner and as a guest | RN-018 | `crates/server/tests/integration/entrance.rs` | done |
| The bar and where a view ends | A2, A3 | `web/tests/unit/view-as.test.tsx` | done |
| A course seen as a learner in a browser | Main flow, A2, A4 | `web/tests/e2e/view-as.spec.ts` | done |
