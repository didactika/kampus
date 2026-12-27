---
id: DATA-FORUM
status: accepted
origin: requirements
sourceOfTruth: model
---

# Data model: forum

PostgreSQL schema `activity_forum`, owned by `kampus-activity-forum`. The instructions, the kind, the dates and the limits are settings of the course module, kept by [activities](./activities.md). Rules refer to the [forum domain model](../../00-domain-model/forum.md). Names are logical; physically the schema carries the installation prefix (DEC-039).

![Schema of the forum](./forum.svg)

## Tables

| Table | Columns | Constraints and indexes |
| --- | --- | --- |
| `discussion` | `id`, `course_module_id` FK → `activities.course_module` (`CASCADE`), `main`, `of_group`, `group_id` FK → `courses.group` (`SET NULL`, nullable), `title` (nullable), `account_id` FK → `identity.account` (`SET NULL`, nullable), `created_at`, `last_number`, `messages`, `private_messages`, `last_at`, `last_by` FK → `identity.account` (`SET NULL`, nullable), `pinned`, `closed_at` (nullable) | Index (`course_module_id`, `pinned`, `last_at`, `id`). `main` is the one of a forum that is one discussion; `of_group` stays when its group is deleted (RN-341) |
| `message` | `id`, `discussion_id` FK → `discussion` (`CASCADE`), `number`, `thread`, `parent_id` FK → `message` (`CASCADE`, nullable), `account_id` FK → `identity.account` (`SET NULL`, nullable), `body`, `words`, `created_at`, `edited_at` (nullable), `edited_by` FK → `identity.account` (`SET NULL`, nullable), `deleted_at` (nullable), `private`, `to_account_id` FK → `identity.account` (`SET NULL`, nullable), `sent_key` (nullable), `version` | `UNIQUE` (`discussion_id`, `number`), (`discussion_id`, `thread`, `number`) and (`account_id`, `sent_key`). Index (`account_id`, `created_at`) |
| `message_version` | `id`, `message_id` FK → `message` (`CASCADE`), `version`, `title` (nullable), `body`, `files`, `account_id` FK → `identity.account` (`SET NULL`, nullable), `written_at` | `UNIQUE` (`message_id`, `version`). One for each change, with what there was before it (RN-345) |
| `message_file` | `id`, `message_id` FK → `message` (`CASCADE`), `file_id` FK → `files.file` (`CASCADE`), `position` | `UNIQUE` (`file_id`) |
| `reading` | `id`, `discussion_id` FK → `discussion` (`CASCADE`), `account_id` FK → `identity.account` (`CASCADE`), `number` | `UNIQUE` (`discussion_id`, `account_id`) |
| `participant` | `id`, `course_module_id` FK → `activities.course_module` (`CASCADE`), `account_id` FK → `identity.account` (`CASCADE`), `discussions`, `answers`, `last_at` | `UNIQUE` (`course_module_id`, `account_id`) |
| `following` | `id`, `course_module_id` FK → `activities.course_module` (`CASCADE`), `account_id` FK → `identity.account` (`CASCADE`), `told` | `UNIQUE` (`course_module_id`, `account_id`). `mine`, `started` or `everything` (RN-352); without a row, what the forum says |
| `discussion_following` | `id`, `discussion_id` FK → `discussion` (`CASCADE`), `account_id` FK → `identity.account` (`CASCADE`), `follows` | `UNIQUE` (`discussion_id`, `account_id`). `false` is whoever does not want to hear of it |
| `person` | `id`, `account_id` FK → `identity.account` (`CASCADE`), `daily` | `UNIQUE` (`account_id`). What a person chose for all their forums (RN-354) |
| `summary_item` | `id`, `message_id` FK → `message` (`CASCADE`), `account_id` FK → `identity.account` (`CASCADE`) | `UNIQUE` (`message_id`, `account_id`). What waits for the next summary of a person; it goes once it is sent |

## Reading a page

A forum may hold hundreds of thousands of messages, and nobody reads it whole. A page of discussions comes from their index, with how many messages each has and its last one kept in the row as they are written, so nothing is counted to show a list. A page of a discussion comes from (`discussion_id`, `thread`, `number`), which is the order in which it is read: `thread` is the number of the answer from which a message hangs, however deep it is. Neither number leaves the service, nor does the cursor of a page tell them: it is the message where the page ends.

`messages` counts what everybody reads and `private_messages` the answers to one person, so the second are only looked for where there are some, to tell each person how many messages they read.

## What was not read

`reading` has one row for each discussion a person opened, not one for each message: what they have not read is what has a greater number and is theirs to read. A person who never opened a discussion has no row. Marking a whole forum as read is one statement.

## Writing

Whoever writes takes the next number of the discussion by updating its row, which holds it until the end of the transaction. What one person may do once, or some times, is checked with a lock of theirs in the forum. `sent_key` is made by the client for each message, so to send it again finds the one that was written (RN-351).

## Telling

A message is told by a job that is made with it, in the same transaction, and runs up to five minutes later. It works out who is told in a few statements however many people the course has: whoever chose something, whoever is told without choosing, and of them who would find the message. Only the conditions of an activity are asked person by person. Everybody is notified in one statement, and what is kept for the summaries in another. The summaries of a day are worked out message by message, and those who have the same one are notified at once.

## Searching

`words` has the text of the message, and the title with the first one, without format, accents or capitals. It is read for the messages of the forum that is searched.

## Settings

`activity_forum.edit_minutes`: for how many minutes people may change or delete what they wrote; 30 where no scope says. It comes down the platform, the tenant, the campus, the categories and the course, and needs `courses.course.update` in each.
