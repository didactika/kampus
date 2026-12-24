---
id: DATA-MATERIALS
status: accepted
origin: requirements
sourceOfTruth: model
---

# Data model: materials

The page, the file, the link and the label keep nothing of their own: what they are is in the settings of their course module and in the files of [activities](./activities.md). The folder has PostgreSQL schema `activity_folder`, owned by `kampus-activity-folder`. Rules refer to the [materials domain model](../../00-domain-model/materials.md). Names are logical; physically the schema carries the installation prefix (DEC-039).

![Schema of the folder](./materials.svg)

## Tables

| Table | Columns | Constraints and indexes |
| --- | --- | --- |
| `entry` | `id`, `course_module_id` FK → `activities.course_module` (`CASCADE`), `path` (1,000), `file_id` FK → `files.file` (`CASCADE`, nullable; none is a folder), `created_at` | `UNIQUE` (`course_module_id`, `path`), which also finds the entries of a folder; `UNIQUE` (`file_id`), the owner of each file of the area `activity_folder.files` |

What is inside a folder is a path and not a row that names its parent: a folder is read, moved and written in a ZIP in one statement whatever its depth, and a change of name is one update of a prefix (DEC-100). The changes of one folder wait for each other with an advisory lock of the transaction.

## Settings

| Key | Kind | From the start | Permission |
| --- | --- | --- | --- |
| `activity_folder.archive_max_mb` | Whole number, 0 to 10,000 | 500 | `files.quota.manage` |
| `activity_link.embed_sites` | Text, a site per line | Empty | `activity_link.sites.manage` |
