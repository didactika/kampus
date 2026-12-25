---
id: DATA-CHOICE
status: accepted
origin: requirements
sourceOfTruth: model
---

# Data model: choice

PostgreSQL schema `activity_choice`, owned by `kampus-activity-choice`. The question, the options as they are written and how they are answered are settings of the course module, kept by [activities](./activities.md). Rules refer to the [choice domain model](../../00-domain-model/choice.md). Names are logical; physically the schema carries the installation prefix (DEC-039).

![Schema of the choice](./choice.svg)

## Tables

| Table | Columns | Constraints and indexes |
| --- | --- | --- |
| `option` | `course_module_id` FK → `activities.course_module` (`CASCADE`), `id`, `text`, `places` (nullable; none is without a limit) | `PRIMARY KEY` (`course_module_id`, `id`), as a copy keeps the identifiers of its options |
| `answer` | `id`, `course_module_id` FK → `activities.course_module` (`CASCADE`), `option_id`, `account_id` FK → `identity.account` (`CASCADE`), `by_id` FK → `identity.account` (`SET NULL`, nullable), `answered_at` | `UNIQUE` (`course_module_id`, `option_id`, `account_id`), which also counts the answers of an option; (`course_module_id`, `option_id`) FK → `option` (`CASCADE`); index (`course_module_id`, `account_id`) |

The options are written twice on purpose. The settings are what the teacher edits, copies and takes out; `option` follows them in the same transaction, so that an answer points to something that is there and that has a row to lock (DEC-103).

## Places

Whoever answers locks the rows of the options with places they ask for, in the order of their identifiers, counts the answers and writes theirs. Those without places are only held, so nobody deletes them meanwhile and people do not wait for each other. The changes of one person in one choice wait with an advisory lock of the transaction.

## Settings

It has none of the campus.
