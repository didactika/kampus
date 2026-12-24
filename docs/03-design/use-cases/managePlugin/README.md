---
id: UC-050
name: managePlugin
title: Upgrade, disable or remove a plugin
status: accepted
origin: requirements
sourceOfTruth: model
---

# UC-050 Upgrade, disable or remove a plugin — design realization

| Overview | Requirements | Analysis | Design | Implementation | Tests |
| --- | --- | --- | --- | --- | --- |
| [Use cases](../../../01-requirements/use-case-overview.svg) | [Requirements](../../../01-requirements/use-cases/managePlugin/README.md) | [Analysis](../../../02-analysis/use-cases/managePlugin/README.md) | **Design** | [Implementation](../../../04-implementation/use-cases/managePlugin/README.md) | [Tests](../../../04-implementation/use-cases/managePlugin/README.md#tests) |

Analysis: [README](../../../02-analysis/use-cases/managePlugin/README.md)

## Elements

| Design element | Kind | Code target |
| --- | --- | --- |
| Enabling, disabling, turning down | service | `crates/plugins/src/service/state.rs` |
| Removing | service | `crates/plugins/src/service/remove.rs` |
| Failures | service | `crates/plugins/src/service/failure.rs` |
| The list of plugins | page | `web/src/features/admin/plugins/PluginsList.tsx` |
| The page of a plugin and its failures | page | `web/src/features/admin/plugins/PluginPage.tsx`, `PluginFailures.tsx` |
| Removing it | dialog | `web/src/features/admin/plugins/RemoveDialog.tsx` |
| `/api/v1/plugins/installations/{component}` | API endpoints | `docs/03-design/api/plugins.openapi.yaml` |

## Sequence

![Sequence](./sequence.svg)

## Data touched

| Table or entity | Operation |
| --- | --- |
| plugins.plugin, plugins.version, plugins.failure, plugins.file | update, insert |
| the plugin's own schema | migrate, drop |
