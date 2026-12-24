---
id: UC-062
name: manageFolder
title: Keep the files of a folder
status: accepted
origin: requirements
sourceOfTruth: model
---

# UC-062 Keep the files of a folder — design realization

| Overview | Requirements | Analysis | Design | Implementation | Tests |
| --- | --- | --- | --- | --- | --- |
| [Use cases](../../../01-requirements/use-case-overview.svg) | [Requirements](../../../01-requirements/use-cases/manageFolder/README.md) | [Analysis](../../../02-analysis/use-cases/manageFolder/README.md) | **Design** | [Implementation](../../../04-implementation/use-cases/manageFolder/README.md) | [Tests](../../../04-implementation/use-cases/manageFolder/README.md#tests) |

Analysis: [README](../../../02-analysis/use-cases/manageFolder/README.md)

## Elements

| Design element | Kind | Code target |
| --- | --- | --- |
| Folder service | service | `crates/activity/plugins/folder/src/service/edit.rs` |
| `POST`, `PUT` and `DELETE /api/v1/activity_folder/folders/{id}/entries` | API endpoints | `crates/activity/plugins/folder/src/http/mod.rs` |
| `FolderFiles`, `FolderDialogs` | web components | `crates/activity/plugins/folder/web/src` |

## Sequence

![Sequence](./sequence.svg)

## Data touched

| Table or entity | Operation |
| --- | --- |
| activity_folder.entry | insert, update the path, delete |
| files.file | attach, rename, detach |
