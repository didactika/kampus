---
id: UC-049
name: installPlugin
title: Install a plugin
status: accepted
origin: requirements
sourceOfTruth: model
---

# UC-049 Install a plugin — implementation

| Overview | Requirements | Analysis | Design | Implementation | Tests |
| --- | --- | --- | --- | --- | --- |
| [Use cases](../../../01-requirements/use-case-overview.svg) | [Requirements](../../../01-requirements/use-cases/installPlugin/README.md) | [Analysis](../../../02-analysis/use-cases/installPlugin/README.md) | [Design](../../../03-design/use-cases/installPlugin/README.md) | **Implementation** | [Tests](../../../04-implementation/use-cases/installPlugin/README.md#tests) |

Design: [README](../../../03-design/use-cases/installPlugin/README.md)

## Code

| Element | Kind | Location | Verified |
| --- | --- | --- | --- |
| Taking a package | service | `crates/plugins/src/service/upload.rs` | yes |
| Granting it | service | `crates/plugins/src/service/grant.rs` | yes |
| Its tables | service | `crates/plugins/src/service/migrate.rs` | yes |
| Trusted publishers | service | `crates/plugins/src/service/publisher.rs` | yes |
| The plugins of a process | service | `crates/plugins/src/service/load.rs` | yes |
| `/api/v1/plugins/packages`, `/api/v1/plugins/installations/{component}/grant` | API endpoints | `crates/plugins/src/http/mod.rs` | yes |

## Tests

| Test | Covers | Location | Result |
| --- | --- | --- | --- |
| a_plugin_is_installed_once_its_publisher_is_trusted_and_what_it_asks_for_is_granted | RN-203, RN-204, RN-205, RN-207 | `crates/server/tests/integration/plugins.rs` | pass |
| only_whoever_manages_plugins_reaches_them | `plugins.manage` | `crates/server/tests/integration/plugins.rs` | pass |
| a_plugin_cannot_take_the_place_of_another_publisher_nor_lose_its_signature | RN-203 | `crates/server/tests/integration/plugins.rs` | pass |
| a_name_of_the_build_is_nobody_elses | RN-204 | `crates/server/tests/integration/plugins.rs` | pass |
| the_campus_answers_a_plugin_as_whoever_it_works_for_would_be_answered | RN-206 | `crates/server/tests/integration/plugins.rs` | pass |
