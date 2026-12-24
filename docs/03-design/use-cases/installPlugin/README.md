---
id: UC-049
name: installPlugin
title: Install a plugin
status: accepted
origin: requirements
sourceOfTruth: model
---

# UC-049 Install a plugin — design realization

| Overview | Requirements | Analysis | Design | Implementation | Tests |
| --- | --- | --- | --- | --- | --- |
| [Use cases](../../../01-requirements/use-case-overview.svg) | [Requirements](../../../01-requirements/use-cases/installPlugin/README.md) | [Analysis](../../../02-analysis/use-cases/installPlugin/README.md) | **Design** | [Implementation](../../../04-implementation/use-cases/installPlugin/README.md) | [Tests](../../../04-implementation/use-cases/installPlugin/README.md#tests) |

Analysis: [README](../../../02-analysis/use-cases/installPlugin/README.md)

## Elements

| Design element | Kind | Code target |
| --- | --- | --- |
| Taking a package | service | `crates/plugins/src/service/upload.rs` |
| Granting it | service | `crates/plugins/src/service/grant.rs` |
| Its tables | service | `crates/plugins/src/service/migrate.rs` |
| Trusted publishers | service | `crates/plugins/src/service/publisher.rs` |
| The plugins of a process | service | `crates/plugins/src/service/load.rs` |
| The page of a plugin, with what a version asks for | page | `web/src/features/admin/plugins/PluginPage.tsx`, `GrantReview.tsx` |
| Bringing a package | dialog | `web/src/features/admin/plugins/InstallDialog.tsx` |
| The publishers | page | `web/src/features/admin/plugins/Publishers.tsx` |
| `/api/v1/plugins/packages`, `/api/v1/plugins/installations/{component}/grant` | API endpoints | `docs/03-design/api/plugins.openapi.yaml` |

## Sequence

![Sequence](./sequence.svg)

## Data touched

| Table or entity | Operation |
| --- | --- |
| plugins.publisher, plugins.plugin, plugins.version, plugins.package, plugins.grant, plugins.migration | insert, update |
| the plugin's own schema | create |
