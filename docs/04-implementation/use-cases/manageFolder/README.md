---
id: UC-062
name: manageFolder
title: Keep the files of a folder
status: accepted
origin: requirements
sourceOfTruth: model
---

# UC-062 Keep the files of a folder — implementation

| Overview | Requirements | Analysis | Design | Implementation | Tests |
| --- | --- | --- | --- | --- | --- |
| [Use cases](../../../01-requirements/use-case-overview.svg) | [Requirements](../../../01-requirements/use-cases/manageFolder/README.md) | [Analysis](../../../02-analysis/use-cases/manageFolder/README.md) | [Design](../../../03-design/use-cases/manageFolder/README.md) | **Implementation** | [Tests](../../../04-implementation/use-cases/manageFolder/README.md#tests) |

Design: [README](../../../03-design/use-cases/manageFolder/README.md)

## Code

| Element | Kind | Location | Verified |
| --- | --- | --- | --- |
| Folder service | service | `crates/activity/plugins/folder/src/service/edit.rs` | yes |
| `POST`, `PUT` and `DELETE /api/v1/activity_folder/folders/{id}/entries` | API endpoints | `crates/activity/plugins/folder/src/http/mod.rs` | yes |
| `FolderFiles`, `FolderDialogs` | web components | `crates/activity/plugins/folder/web/src` | yes |

## Tests

| Test | Covers | Location | Result |
| --- | --- | --- | --- |
| Files and folders are added, renamed, moved and deleted, with everything inside | RN-245, RN-247 | `crates/activity/plugins/folder/tests/integration/entries.rs` | passing |
| Names any system keeps, and the number of a repeated one | RN-246 | `crates/activity/plugins/folder/tests/unit/path.rs` | passing |
| A teacher makes a folder and puts files in it | RN-245, RN-246 | `web/tests/e2e/resources.spec.ts` | passing |
