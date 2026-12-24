---
id: UC-050
name: managePlugin
title: Upgrade, disable or remove a plugin
status: accepted
origin: requirements
sourceOfTruth: model
---

# UC-050 Upgrade, disable or remove a plugin — implementation

| Overview | Requirements | Analysis | Design | Implementation | Tests |
| --- | --- | --- | --- | --- | --- |
| [Use cases](../../../01-requirements/use-case-overview.svg) | [Requirements](../../../01-requirements/use-cases/managePlugin/README.md) | [Analysis](../../../02-analysis/use-cases/managePlugin/README.md) | [Design](../../../03-design/use-cases/managePlugin/README.md) | **Implementation** | [Tests](../../../04-implementation/use-cases/managePlugin/README.md#tests) |

Design: [README](../../../03-design/use-cases/managePlugin/README.md)

## Code

| Element | Kind | Location | Verified |
| --- | --- | --- | --- |
| Enabling, disabling, turning down | service | `crates/plugins/src/service/state.rs` | yes |
| Removing | service | `crates/plugins/src/service/remove.rs` | yes |
| Failures | service | `crates/plugins/src/service/failure.rs` | yes |
| The list of plugins | page | `web/src/features/admin/plugins/PluginsList.tsx` | yes |
| The page of a plugin and its failures | page | `web/src/features/admin/plugins/PluginPage.tsx`, `PluginFailures.tsx` | yes |
| Removing it | dialog | `web/src/features/admin/plugins/RemoveDialog.tsx` | yes |
| `/api/v1/plugins/installations/{component}` | API endpoints | `crates/plugins/src/http/mod.rs` | yes |

## Tests

| Test | Covers | Location | Result |
| --- | --- | --- | --- |
| a_new_version_takes_its_place_with_its_tables_and_anything_else_is_refused | RN-205, RN-207 | `crates/server/tests/integration/plugins.rs` | pass |
| every_process_learns_of_a_change_without_a_restart | RN-209 | `crates/server/tests/integration/plugins.rs` | pass |
| a_plugin_that_keeps_failing_is_disabled_and_whoever_manages_plugins_is_told | RN-208 | `crates/server/tests/integration/plugins.rs` | pass |
| a_plugin_is_removed_with_its_tables_once_it_is_confirmed_and_comes_back_empty | RN-210 | `crates/server/tests/integration/plugins.rs` | pass |
| is removed once its name is written, and says what is lost | RN-210 | `web/tests/unit/plugin-admin.test.tsx` | pass |
| every plugin is in one list, and is found by its name and its origin | RN-209 | `web/tests/e2e/plugins.spec.ts` | pass |
| the_accounts_of_its_tables_are_exported_and_erased_without_the_plugin | RN-209, RN-210 | `crates/server/tests/integration/plugins.rs` | pass |
| a_component_that_uses_what_it_was_not_granted_is_not_loaded | RN-205 | `crates/plugin-host/tests/integration/isolation.rs` | pass |
