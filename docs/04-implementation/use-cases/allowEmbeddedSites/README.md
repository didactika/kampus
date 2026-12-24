---
id: UC-065
name: allowEmbeddedSites
title: Choose the sites links may show inside a page
status: accepted
origin: requirements
sourceOfTruth: model
---

# UC-065 Choose the sites links may show inside a page — implementation

| Overview | Requirements | Analysis | Design | Implementation | Tests |
| --- | --- | --- | --- | --- | --- |
| [Use cases](../../../01-requirements/use-case-overview.svg) | [Requirements](../../../01-requirements/use-cases/allowEmbeddedSites/README.md) | [Analysis](../../../02-analysis/use-cases/allowEmbeddedSites/README.md) | [Design](../../../03-design/use-cases/allowEmbeddedSites/README.md) | **Implementation** | [Tests](../../../04-implementation/use-cases/allowEmbeddedSites/README.md#tests) |

Design: [README](../../../03-design/use-cases/allowEmbeddedSites/README.md)

## Code

| Element | Kind | Location | Verified |
| --- | --- | --- | --- |
| Setting `activity_link.embed_sites` | setting | `crates/activity/plugins/link/src/settings/campus.rs` | yes |
| Page that shows a site inside | API endpoint | `crates/activity/plugins/link/src/http/mod.rs` | yes |

## Tests

| Test | Covers | Location | Result |
| --- | --- | --- | --- |
| A site and its subdomains, by the list of the campus | RN-250 | `crates/activity/plugins/link/tests/unit` | passing |
| A site is shown once the campus allows it | RN-250 | `crates/activity/plugins/link/tests/integration/links.rs` | passing |
