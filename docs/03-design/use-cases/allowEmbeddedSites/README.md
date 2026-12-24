---
id: UC-065
name: allowEmbeddedSites
title: Choose the sites links may show inside a page
status: accepted
origin: requirements
sourceOfTruth: model
---

# UC-065 Choose the sites links may show inside a page — design realization

| Overview | Requirements | Analysis | Design | Implementation | Tests |
| --- | --- | --- | --- | --- | --- |
| [Use cases](../../../01-requirements/use-case-overview.svg) | [Requirements](../../../01-requirements/use-cases/allowEmbeddedSites/README.md) | [Analysis](../../../02-analysis/use-cases/allowEmbeddedSites/README.md) | **Design** | [Implementation](../../../04-implementation/use-cases/allowEmbeddedSites/README.md) | [Tests](../../../04-implementation/use-cases/allowEmbeddedSites/README.md#tests) |

Analysis: [README](../../../02-analysis/use-cases/allowEmbeddedSites/README.md)

## Elements

| Design element | Kind | Code target |
| --- | --- | --- |
| Setting `activity_link.embed_sites` | setting | `crates/activity/plugins/link/src/settings/campus.rs` |
| Page that shows a site inside | API endpoint | `crates/activity/plugins/link/src/http/mod.rs` |

## Sequence

![Sequence](./sequence.svg)

## Data touched

| Table or entity | Operation |
| --- | --- |
| settings.value | insert, update |
