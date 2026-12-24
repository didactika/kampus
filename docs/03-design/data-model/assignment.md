---
id: DATA-ASSIGNMENT
status: accepted
origin: requirements
sourceOfTruth: model
---

# Data model: assignment

PostgreSQL schema `activity_assignment`, owned by `kampus-activity-assignment`. What is asked for, the dates and the highest grade are settings of the course module, kept by [activities](./activities.md); the grade that counts is that of [records](./records.md). Rules refer to the [assignment domain model](../../00-domain-model/assignment.md). Names are logical; physically the schema carries the installation prefix (DEC-039).

![Schema of the assignment](./assignment.svg)

## Tables

| Table | Columns | Constraints and indexes |
| --- | --- | --- |
| `submission` | `id`, `course_module_id` FK → `activities.course_module` (`CASCADE`), `account_id` FK → `identity.account` (`CASCADE`, nullable), `group_id` FK → `courses.group` (`CASCADE`, nullable), `attempt`, `state` (`draft`, `submitted`, `returned`), `text` (nullable), `words`, `declared_at`, `handed_in_at`, `returned_at` (nullable), `changed_at`, `version` | `UNIQUE` (`course_module_id`, `account_id`, `attempt`) and (`course_module_id`, `group_id`, `attempt`); exactly one of `account_id` and `group_id`; `attempt` positive |
| `submission_file` | `id`, `submission_id` FK → `submission` (`CASCADE`), `file_id` FK → `files.file` (`CASCADE`), `position` | `UNIQUE` (`file_id`) |
| `grade` | `id`, `submission_id` FK → `submission` (`CASCADE`), `value` (nullable), `feedback` (nullable), `graded_by` FK → `identity.account` (`SET NULL`, nullable), `graded_at`, `version` | `UNIQUE` (`submission_id`) |
| `feedback_file` | `id`, `grade_id` FK → `grade` (`CASCADE`), `file_id` FK → `files.file` (`CASCADE`), `position` | `UNIQUE` (`file_id`) |
| `history` | `id`, `submission_id` FK → `submission` (`CASCADE`), `what`, `by_id` FK → `identity.account` (`SET NULL`, nullable), `happened_at`, `grade_before`, `grade_after`, `note` (nullable) | index (`submission_id`, `happened_at`) |

Somebody who is graded without having handed anything in has a draft without content, for the grade to belong to; it is not told as work.

## One change at a time

The changes of the work and of the grade of one person in one assignment wait with an advisory lock of the transaction, also when there is no row yet. The version given with a change is compared under it: `submission.version` for its author and `grade.version` for whoever grades, so neither makes the other start again.

A grade is written here and in `records` in the same transaction, on the same connection.

## Files

The files people hand in are in the area `activity_assignment.work`, and those given back in `activity_assignment.feedback`. Each row owns its file: when it goes, by itself or with its course module, the file goes too. Who may read a file is asked of the assignment each time, never of its address.

## The list of submissions

Where the work of everybody stands is read at once from `submission` and `grade`; who is expected, who may be looked at and the order by name are of the [people of an activity](./activities.md). What a page shows takes the same number of queries whatever its size, with the dates of each person.

## Settings

| Key | Value | Default | Levels |
| --- | --- | --- | --- |
| `activity_assignment.campus_declaration` | What people accept when they declare the work is their own, unless the assignment has its own text | empty: the client has one in the language of each person | platform, campus |
