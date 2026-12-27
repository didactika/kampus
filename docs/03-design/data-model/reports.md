---
id: DATA-REPORTS
status: accepted
origin: requirements
sourceOfTruth: model
---

# Data model: reports

PostgreSQL schema `reports`, owned by `kampus-reports`, following DEC-014, DEC-021 and DEC-022. Rules refer to the [reports domain model](../../00-domain-model/reports.md). Names are logical; physically the schema carries the installation prefix, `kmp_reports` by default (DEC-039).

![reports schema](./reports.svg)

## Tables

| Table | Columns | Constraints and indexes |
| --- | --- | --- |
| `export` | `id`, `scope_id` FK → `access.scope` (`CASCADE`), `report` (the code of the declaration), `requested_by` FK → `identity.account` (`CASCADE`), `choices` (JSON, what it was narrowed by), `state` (`pending`, `completed`, `failed`), `rows`, `file_id` FK → `files.file` (`SET NULL`), `error`, `schedule_id` FK → `schedule` (`SET NULL`) and `sent_at` (of one that is sent, which time), `created_at`, `completed_at`, `expires_at` | `CHECK` of `state`; indexes (`requested_by`, `scope_id`, `created_at`), (`scope_id`), (`file_id`), (`schedule_id`); the daily job `reports.export_expire` removes what is past its week, with its file (RN-330) |
| `schedule` | `id`, `scope_id` FK → `access.scope` (`CASCADE`), `report`, `owner_id` FK → `identity.account` (`CASCADE`), `choices` (JSON), `every` (`week`, `month`), `next_at`, `sending_at` (the time being sent, until its files are written), `created_at` | `CHECK` of `every`; indexes (`owner_id`, `scope_id`), (`scope_id`), (`next_at`); the job `reports.send` looks every fifteen minutes at what is due (RN-335) |
| `schedule_reader` | `schedule_id` FK → `schedule` (`CASCADE`), `account_id` FK → `identity.account` (`CASCADE`) | PK (`schedule_id`, `account_id`); index (`account_id`) |

A report has no table: it is a declaration of the module that owns its data, read from the tables of that module. The rows of a report are never kept here, only the file somebody asked for.

## Anti-patterns avoided (DEC-014)

| Avoided | How |
| --- | --- |
| A module that reads the tables of every other to tell of them | Each module reads its own, behind the declaration |
| Queries written by hand and kept in the database | The reports are part of the code, with their tests |
| Files that stay for ever with personal data in them | They go after a week, and with the account |
