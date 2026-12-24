---
id: DATA-RECORDS
status: accepted
origin: requirements
sourceOfTruth: model
---

# Data model: academic records

PostgreSQL schema `records`, owned by `kampus-records`, following DEC-014, DEC-021, DEC-022, DEC-023 and DEC-026. Rules refer to the [records domain model](../../00-domain-model/records.md). Names are logical; physically the schema carries the installation prefix, `kmp_records` by default (DEC-039).

![Records schema](./records.svg)

## Tables

| Table | Columns | Constraints and indexes |
| --- | --- | --- |
| `category` | `id`, `course_id` FK → `courses.course` (`CASCADE`), `parent_id` FK → `category` (`CASCADE`), `root_course_id` FK → `courses.course` (`CASCADE`, set only on the root), `name`, `method`, `drop_lowest`, `keep_highest`, `exclude_empty`, `sort_key` (`C` collation), `version` | `CHECK` method in the eight methods; `CHECK` drop and keep not negative (the service refuses both set); one root per course (`UNIQUE` (`root_course_id`), which is null for every other category); `UNIQUE` (`parent_id`, `sort_key`); created with the first change of a course, with the total of the course |
| `record` | `id`, `course_id` FK (`CASCADE`), `kind` (`activity`, `manual`, `category_total`, `course_total`), `title`, `course_module_id` FK → `activities.course_module` (`CASCADE`, nullable), `item_number`, `category_id` FK → `category` (`CASCADE`, the category that aggregates it; null for the course total), `total_of_id` FK → `category` (`CASCADE`, the category a total totals), `grade_type`, `min`, `max`, `pass_grade`, `weight` numeric(9,5), `extra_credit`, `multiplier` numeric(9,5), `offset_value`, `hidden_until`, `locked_at`, `sort_key` (`C` collation), `version`; `scale_id` arrives with scales | `UNIQUE` (`course_module_id`, `item_number`) makes an activity declare each of its grades once; `UNIQUE` (`total_of_id`) gives each category one total; `UNIQUE` (`category_id`, `sort_key`); `CHECK` `max` > `min` |
| `entry` | `id`, `record_id` FK (`CASCADE`), `account_id` FK → `identity.account` (`CASCADE`), `raw` numeric(12,5), `text`, `feedback`, `source` (`activity`, `teacher`, `import`, `formula`), `actor` (soft reference to the account that made it), `at`, `position` identity | Append-only; index (`record_id`, `account_id`, `at`); `position` (step 9) numbers the entries as they are written, under the lock of their grade, and `UNIQUE` (`record_id`, `account_id`, `position`) orders them: the last one is the last said, even when the clock is set back |
| `grade` | `record_id` FK (`CASCADE`), `account_id` FK → `identity.account` (`CASCADE`), `raw`, `final` numeric(12,5), `text`, `overridden`, `excluded`, `hidden_until`, `locked_at`, `version`, `updated_at` | PK (`record_id`, `account_id`) — the upsert target (RN-096); the same grade sent again does not touch the row, so its version only moves with a real change |
| `scale` | `id`, `scope_id` FK → `access.scope`, `code`, `name` (step 8), `version`, `items` text[], `withdrawn_at` | `UNIQUE` (`scope_id`, `code`, `version`); a withdrawn scale is not offered any more and the records that use it keep it (step 7) |
| `letter_set` | `id`, `scope_id` FK, `version` | `UNIQUE` (`scope_id`, `version`) |
| `letter_band` | `letter_set_id` FK (`CASCADE`), `min_percent` numeric(9,5), `letter` | PK (`letter_set_id`, `min_percent`) |
| `formula` | `record_id` PK FK (`CASCADE`), `expression`, `updated_at` | Parsed and validated on save; a manual record or a total, never the record of an activity (step 5) |
| `formula_dependency` | `record_id` FK → `formula` (`CASCADE`), `depends_on_id` FK → `record` (`CASCADE`; deleting a record a formula reads is refused by the service, RN-107) | PK (`record_id`, `depends_on_id`); cycles refused on save (RN-107) |
| `export` | `id`, `course_id` FK → `courses.course` (`CASCADE`), `requested_by` FK → `identity.account` (`CASCADE`), `include_inactive`, `state` (`pending`, `completed`, `failed`, `expired`), `file_id` FK → `files.file` (`SET NULL`), `error`, `created_at`, `completed_at`, `expires_at` | Index (`course_id`, `requested_by`, `created_at`); the CSV is a file of the area `records.export` read only by whoever asked, for 7 days (step 6) |
| `recalculation` | `course_id` FK → `courses.course` (`CASCADE`), `account_id` FK → `identity.account` (`CASCADE`), `queued_at` | PK (`course_id`, `account_id`); the queue of people whose totals are recalculated (RN-099): a change inserts the people it touches with `ON CONFLICT DO NOTHING`, and the job `records.recalculate` takes a batch with `FOR UPDATE SKIP LOCKED`, reads what the whole batch needs at once, recomputes everyone from the deepest category up in the same transaction and deletes the rows whose `queued_at` it read, in the order of the key, so a failure leaves them queued and a change made meanwhile is worked out again |
| `condition_grade` | `condition_id` PK FK → `activities.condition` (`CASCADE`), `record_id` FK → `record` (`CASCADE`), `min_percent`, `max_percent` (shares of the range of the record, 0 to 100) | The kind `records.grade` is declared by records, which owns its leaf table (DEC-045, DEC-079); deleting the record takes the leaf, and the tree shows it broken and never opens (step 4) |

The categories, grade records, entries and grades (step 1) the recalculation queue (step 2), and scales and letter sets (step 3) exist; the grade condition is step 4, formulas step 5 and exports step 6. A formula writes the records it reads as `[[<record id>]]` with numbers, `+ - * /`, parentheses and `min`, `max`, `sum`, `average`, `round`, `floor`, `ceil`, `abs`; it is computed by the recalculation job together with the totals, in an order where every derived record comes after what it reads, and a formula that would read itself, directly or through a total, is refused. A record without a grade, or a division by zero, gives no result, and the result stays within the range of the record. A scale record takes the range of its scale, from the first item (1) to the last, and grades with the position of an item; a record keeps the version of the scale it was set up with, and a scale or a letter set is available in its scope and below, the nearest definition winning. A scale is read by its name; one defined without a code gets it from its name, and it is not the code of any scale of the scope or above, so it hides none. A grade written without a number nor a text takes away the grade given: the row stays without a value, the entry says so, and an override counts until it is removed. A total is a record whose grades are derived: the job computes each category from its children with the aggregation of its method (mean, weighted mean, simple weighted mean, natural, median, lowest, highest, mode), a natural category gives its total the range its children add up to, a total can be overridden, and a total that adds up something hidden is hidden from whoever may not see it. Grades survive the end of a participation (RN-105): nothing is deleted when an enrolment ends, the grader report has everyone who takes part and, marked as not active, those who left and keep grades, exports leave the latter out unless asked to include them, and a person sees their own shown grades again when they come back.

How grades read is a setting of the campus, a category or a course: `records.display` (`points`, `percentage` or `letter`) and `records.decimals` (0 to 5, 2 by default). The tree of a course gives both, with the scales its records use and the letters that apply, so a client shows a grade without asking again.

A total or a formula that takes in a grade its owner may not see yet would tell it, so what a person reads leaves out every result that a hidden grade, or a grade of a hidden record or course module, went into, directly or through another result. The type, range or scale of a record does not change once it has grades (`records.record_graded`), and a locked total keeps its value when it is recalculated.

## Anti-patterns avoided (DEC-014)

| Avoided | How |
| --- | --- |
| Totals cached and recomputed by the first reader | Derived by a job; reads have no side effects |
| One coefficient column whose meaning changes with the parent's method | Typed `weight` and `extra_credit` columns validated per method |
| History written only for some changes; dates reused with other meanings | Append-only entries with source, actor and time |
| Scale items as a comma list | Versioned scales with an array of items |
| Uniqueness of activity records checked in code | Unique constraints per course module and item |
