---
id: UC-063
name: readFolder
title: Read a folder, or take it whole
status: accepted
origin: requirements
sourceOfTruth: model
---

# UC-063 Read a folder, or take it whole — implementation

| Overview | Requirements | Analysis | Design | Implementation | Tests |
| --- | --- | --- | --- | --- | --- |
| [Use cases](../../../01-requirements/use-case-overview.svg) | [Requirements](../../../01-requirements/use-cases/readFolder/README.md) | [Analysis](../../../02-analysis/use-cases/readFolder/README.md) | [Design](../../../03-design/use-cases/readFolder/README.md) | **Implementation** | [Tests](../../../04-implementation/use-cases/readFolder/README.md#tests) |

Design: [README](../../../03-design/use-cases/readFolder/README.md)

## Code

| Element | Kind | Location | Verified |
| --- | --- | --- | --- |
| Folder service | service | `crates/activity/plugins/folder/src/service/mod.rs`, `crates/activity/plugins/folder/src/service/archive.rs` | yes |
| `GET /api/v1/activity_folder/folders/{id}` and `/archive` | API endpoints | `crates/activity/plugins/folder/src/http/mod.rs` | yes |
| `FolderView` | web component | `crates/activity/plugins/folder/web/src/FolderView.tsx` | yes |

## Tests

| Test | Covers | Location | Result |
| --- | --- | --- | --- |
| The whole folder in a ZIP, its limit and when it is not offered | RN-248 | `crates/activity/plugins/folder/tests/integration/archive.rs` | passing |
| Who reads the files, and who does not | RN-128, RN-245 | `crates/activity/plugins/folder/tests/integration/entries.rs` | passing |
| A learner opens a file and downloads everything | RN-248 | `web/tests/e2e/resources.spec.ts` | passing |
