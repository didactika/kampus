---
id: UC-051
name: buildPlugin
title: Build and package a plugin
status: accepted
origin: requirements
sourceOfTruth: model
---

# UC-051 Build and package a plugin — implementation

| Overview | Requirements | Analysis | Design | Implementation | Tests |
| --- | --- | --- | --- | --- | --- |
| [Use cases](../../../01-requirements/use-case-overview.svg) | [Requirements](../../../01-requirements/use-cases/buildPlugin/README.md) | [Analysis](../../../02-analysis/use-cases/buildPlugin/README.md) | [Design](../../../03-design/use-cases/buildPlugin/README.md) | **Implementation** | [Tests](../../../04-implementation/use-cases/buildPlugin/README.md#tests) |

Design: [README](../../../03-design/use-cases/buildPlugin/README.md)

## Code

| Element | Kind | Location | Verified |
| --- | --- | --- | --- |
| What a plugin is written with | library | `crates/sdk` | yes |
| Building, testing and packing | library | `crates/sdk-tools`, on `crates/plugin-host/src/harness/mod.rs` | yes |
| `kampus plugin` commands | tool | `tools/kampus` | yes |
| What a new plugin starts from | samples | `samples/plugins` | yes |
| WIT packages | contract | `crates/plugin-host/wit/kampus.wit` | yes |
| Views | contract | `crates/view` | yes |
| What plugins show | service, API endpoints | `crates/plugins/src/service/view.rs`, `crates/plugins/src/http/views.rs` | yes |
| How views are drawn | web | `web/src/features/plugins` | yes |

## Tests

| Test | Covers | Location | Result |
| --- | --- | --- | --- |
| A component that misbehaves ends alone, and what it asks for is checked | RN-204, RN-206, RN-208 | `crates/plugin-host/tests/integration/isolation.rs` | pass |
| The manifest, the capabilities, the tables and the requests | RN-204, RN-206 | `crates/plugin-host/tests/unit/` | pass |
| The harness answers as the database does | RN-206 | `crates/plugin-host/tests/integration/storage.rs` | pass |
| A view is of known elements and within its limits | RN-204, RN-208 | `crates/view/tests/unit/` | pass |
| what_only_shows_something_changes_nothing | RN-208 | `crates/plugin-host/tests/integration/isolation.rs` | pass |
| a_widget_shows_at_its_place_with_the_settings_of_the_page_and_to_whoever_sees_it | RN-204, RN-206 | `crates/server/tests/integration/plugin_views.rs` | pass |
| a_page_opens_for_whoever_holds_its_permission_and_only_shows_the_images_of_its_plugin | RN-204, RN-206 | `crates/server/tests/integration/plugin_views.rs` | pass |
| What a plugin shows is drawn by the campus, with its actions and its forms | RN-204 | `web/tests/unit/plugin-view.test.tsx` | pass |
| nothing_of_the_sample_is_left_but_its_code | RN-204 | `crates/sdk-tools/tests/unit/start.rs` | pass |
| a_new_plugin_becomes_a_signed_package | RN-203, RN-204 | `tools/kampus/tests/integration/main.rs` | pass |
| The samples, on a campus in memory | RN-204, RN-206, RN-208 | `samples/plugins/*/tests/plugin.rs` | pass |
| the_memory_forgets_a_person_as_the_campus_does | RN-206 | `crates/plugin-host/tests/unit/storage.rs` | pass |
| the_sample_of_a_widget_keeps_the_reminders_of_each_person_on_their_home | RN-203 to RN-208 | `crates/server/tests/integration/plugin_samples.rs` | pass |
| the_sample_of_a_local_plugin_takes_suggestions_and_shows_them_to_whoever_may | RN-203 to RN-208 | `crates/server/tests/integration/plugin_samples.rs` | pass |
