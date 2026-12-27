---
id: DATA-QUESTIONS
status: accepted
origin: requirements
sourceOfTruth: model
---

# Data model: question bank

PostgreSQL schema `questions`, owned by `kampus-questions`, following DEC-014, DEC-021 and DEC-022. Rules refer to the [question bank domain model](../../00-domain-model/questions.md). Names are logical; physically the schema carries the installation prefix, `kmp_questions` by default (DEC-039).

![questions schema](./questions.svg)

## Tables

| Table | Columns | Constraints and indexes |
| --- | --- | --- |
| `folder` | `id`, `scope_id` FK → `access.scope` (`CASCADE`), `parent_id` FK → `folder` (`CASCADE`, null at the top), `name`, `created_at` | index (`scope_id`, `parent_id`). Its questions and folders are taken out before it is deleted (RN-368) |
| `question` | `id`, `scope_id` FK → `access.scope` (`CASCADE`), `folder_id` FK → `folder` (`SET NULL`), `type_code`, and what a list shows of its last version: `name`, `excerpt`, `search`, `mark`, `state` (`draft`, `ready`), `version`; `ready_version` (the last one that is ready), `revision` (to change it without overwriting anybody), `retired_at`, `updated_at` | `CHECK` of `state`; indexes (`scope_id`, `updated_at`, `id`), (`folder_id`) |
| `question_version` | `id`, `question_id` FK → `question` (`CASCADE`), `number`, `state`, `name`, `text`, `mark`, `feedback`, `definition` (JSON, what its type keeps), `account_id` FK → `identity.account` (`SET NULL`), `created_at` | `UNIQUE` (`question_id`, `number`); `CHECK` of `state` |
| `question_tag` | `question_id` FK → `question` (`CASCADE`), `tag` | PK (`question_id`, `tag`); index (`tag`) |
| `version_file` | `file_id` FK → `files.file` (`CASCADE`), `version_id` FK → `question_version` (`CASCADE`), `place` (which text), `shown` (`question`, `feedback`, `right`) | PK (`file_id`, `version_id`, `place`); `CHECK` of `shown`; index (`version_id`) |
| `question_use` | `question_id` FK → `question` (`CASCADE`), `course_module_id` FK → `activities.course_module` (`CASCADE`) | PK (`question_id`, `course_module_id`); index (`course_module_id`). What an activity asks, so that it is not deleted (RN-367) |

What a type keeps is one document, since it is always read whole, by the type that wrote it, and nothing is ever looked for inside it. What a bank is searched and narrowed by has its columns.

## Anti-patterns avoided (DEC-014)

| Avoided | How |
| --- | --- |
| A table for each type of question, and one more for its options | The type keeps a typed document, checked before it is written |
| A question that changes under whoever was asked it | A version that is ready is never written again |
| Reading every version to draw a list | The question holds what the list shows of the last one, written with it |
| Text with the addresses of files inside, that nobody can follow | The files of each version are rows, with the text they are in and when it may be read |
