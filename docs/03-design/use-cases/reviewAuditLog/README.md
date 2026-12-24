---
id: UC-036
name: reviewAuditLog
title: Review the audit log
status: accepted
origin: requirements
sourceOfTruth: model
---

# UC-036 Review the audit log — design realization

| Overview | Requirements | Analysis | Design | Implementation | Tests |
| --- | --- | --- | --- | --- | --- |
| [Use cases](../../../01-requirements/use-case-overview.svg) | [Requirements](../../../01-requirements/use-cases/reviewAuditLog/README.md) | [Analysis](../../../02-analysis/use-cases/reviewAuditLog/README.md) | **Design** | [Implementation](../../../04-implementation/use-cases/reviewAuditLog/README.md) | [Tests](../../../04-implementation/use-cases/reviewAuditLog/README.md#tests) |

Analysis: [README](../../../02-analysis/use-cases/reviewAuditLog/README.md)

## Elements

| Design element | Kind | Code target |
| --- | --- | --- |
| Audit query service | service | `crates/events/src/service/audit.rs` |
| `/api/v1/events/scopes/{scope}/audit`, `…/audited-types` | API endpoints | `docs/03-design/api/events.openapi.yaml` |
| `/api/v1/courses/whereabouts` | API endpoint | `docs/03-design/api/courses.openapi.yaml` |
| Activity log | page, and a tab of a category and of a course | `web/src/features/admin/system/ActivityLog.tsx` |

## Sequence

![Sequence](./sequence.svg)

Events does not know who may do what: it asks through the port `Authority` of `kampus-module`, which access fulfils. The log of a scope holds what happened there and below it; an entry is left out when the reader does not hold `events.audit.view` in the place it happened, such as a course that takes it away from a role.

An entry names who did it, what it was about and where by their identifiers; the client asks for their names to who keeps them (`GET /identity/campuses/{campus}/accounts?ids=…`, `GET /courses/whereabouts`), which answer only what the reader may see.

## Data touched

| Table or entity | Operation |
| --- | --- |
| events.audit_entry | select |
