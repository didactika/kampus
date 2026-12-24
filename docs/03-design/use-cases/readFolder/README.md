---
id: UC-063
name: readFolder
title: Read a folder, or take it whole
status: accepted
origin: requirements
sourceOfTruth: model
---

# UC-063 Read a folder, or take it whole — design realization

| Overview | Requirements | Analysis | Design | Implementation | Tests |
| --- | --- | --- | --- | --- | --- |
| [Use cases](../../../01-requirements/use-case-overview.svg) | [Requirements](../../../01-requirements/use-cases/readFolder/README.md) | [Analysis](../../../02-analysis/use-cases/readFolder/README.md) | **Design** | [Implementation](../../../04-implementation/use-cases/readFolder/README.md) | [Tests](../../../04-implementation/use-cases/readFolder/README.md#tests) |

Analysis: [README](../../../02-analysis/use-cases/readFolder/README.md)

## Elements

| Design element | Kind | Code target |
| --- | --- | --- |
| Folder service | service | `crates/activity/plugins/folder/src/service/mod.rs`, `crates/activity/plugins/folder/src/service/archive.rs` |
| `GET /api/v1/activity_folder/folders/{id}` and `/archive` | API endpoints | `crates/activity/plugins/folder/src/http/mod.rs` |
| `FolderView` | web component | `crates/activity/plugins/folder/web/src/FolderView.tsx` |

## Sequence

![Sequence](./sequence.svg)

## Data touched

| Table or entity | Operation |
| --- | --- |
| activity_folder.entry | select |
| files.file, files.blob | select |
