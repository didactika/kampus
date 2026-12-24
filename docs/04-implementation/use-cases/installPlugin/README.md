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
| The page of a plugin, with what a version asks for | page | `web/src/features/admin/plugins/PluginPage.tsx`, `GrantReview.tsx` | yes |
| Bringing a package | dialog | `web/src/features/admin/plugins/InstallDialog.tsx` | yes |
| The publishers | page | `web/src/features/admin/plugins/Publishers.tsx` | yes |
| `/api/v1/plugins/packages`, `/api/v1/plugins/installations/{component}/grant` | API endpoints | `crates/plugins/src/http/mod.rs` | yes |

## Tests

| Test | Covers | Location | Result |
| --- | --- | --- | --- |
| a_plugin_is_installed_once_its_publisher_is_trusted_and_what_it_asks_for_is_granted | RN-203, RN-204, RN-205, RN-207 | `crates/server/tests/integration/plugins.rs` | pass |
| only_whoever_manages_plugins_reaches_them | `plugins.manage` | `crates/server/tests/integration/plugins.rs` | pass |
| what_brings_code_or_takes_data_away_needs_a_recent_sign_in | RN-032, RN-205 | `crates/server/tests/integration/plugins.rs` | pass |
| is upgraded by accepting all it asks for, of the package that was read | RN-205 | `web/tests/unit/plugin-admin.test.tsx` | pass |
| a file that is not a package is refused, and says why | A1 | `web/tests/e2e/plugins.spec.ts` | pass |
| a_plugin_cannot_take_the_place_of_another_publisher_nor_lose_its_signature | RN-203 | `crates/server/tests/integration/plugins.rs` | pass |
| a_name_of_the_build_is_nobody_elses | RN-204 | `crates/server/tests/integration/plugins.rs` | pass |
| the_campus_answers_a_plugin_as_whoever_it_works_for_would_be_answered | RN-206 | `crates/server/tests/integration/plugins.rs` | pass |
