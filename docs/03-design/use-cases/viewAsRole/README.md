---
id: UC-005
name: viewAsRole
title: View a scope as another role
status: accepted
origin: requirements
sourceOfTruth: model
---

# UC-005 View a scope as another role — design realization

| Overview | Requirements | Analysis | Design | Implementation | Tests |
| --- | --- | --- | --- | --- | --- |
| [Use cases](../../../01-requirements/use-case-overview.svg) | [Requirements](../../../01-requirements/use-cases/viewAsRole/README.md) | [Analysis](../../../02-analysis/use-cases/viewAsRole/README.md) | **Design** | [Implementation](../../../04-implementation/use-cases/viewAsRole/README.md) | [Tests](../../../04-implementation/use-cases/viewAsRole/README.md#tests) |

Analysis: [README](../../../02-analysis/use-cases/viewAsRole/README.md)

## Elements

| Design element | Kind | Code target |
| --- | --- | --- |
| View-as service | service | `crates/access/src/service/view_as.rs` |
| Actor of a session that views as a role | HTTP layer | `crates/identity/src/http/mod.rs` |
| Refusal of every change while viewing, except the operations declared `while_viewing` | HTTP layer | `crates/server/src/http/viewing.rs` |
| Bar of the view, dialog that starts it | client | `web/src/features/view-as/` |
| `/api/v1/access/view-as`, `/api/v1/access/scopes/{scope_id}/view-as` | API endpoints | `docs/03-design/api/access.openapi.yaml` |
| `access.view_as_session` | table | `docs/03-design/data-model/access.md` |

## Sequence

![Sequence](./sequence.svg)

## Data touched

| Table or entity | Operation |
| --- | --- |
| access.view_as_session | insert, update |
| events outbox | insert view-as events |
