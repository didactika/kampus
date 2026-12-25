---
id: DATA-SURVEY
status: accepted
origin: requirements
sourceOfTruth: model
---

# Data model: survey

PostgreSQL schema `activity_survey`, owned by `kampus-activity-survey`. The introduction, the dates and how it is answered are settings of the course module, kept by [activities](./activities.md). Rules refer to the [survey domain model](../../00-domain-model/survey.md). Names are logical; physically the schema carries the installation prefix (DEC-039).

![Schema of the survey](./survey.svg)

## Tables

| Table | Columns | Constraints and indexes |
| --- | --- | --- |
| `survey` | `id`, `course_module_id` FK → `activities.course_module` (`CASCADE`), `anonymous`, `version`, `reminded_at` (nullable) | `UNIQUE` (`course_module_id`) |
| `question` | `id`, `course_module_id` FK → `activities.course_module` (`CASCADE`), `position`, `kind` (`section`, `note`, `choice`, `rating`, `number`, `text`), `text`, `content`, `required`, `settings` (its options, range and size), `depends_on_id` FK → `question` (`CASCADE`, nullable), `depends_option_key` (nullable) | Index (`course_module_id`, `position`) |
| `response` | `id`, `course_module_id` FK → `activities.course_module` (`CASCADE`), `account_id` FK → `identity.account` (`CASCADE`, nullable), `submitted_at` (nullable), `waiting` | An anonymous survey leaves the person and the moment empty; `waiting` until it comes in with others (RN-267). Index (`course_module_id`, `waiting`) |
| `answer` | `id`, `response_id` FK → `response` (`CASCADE`), `question_id` FK → `question` (`CASCADE`), `option_key` (nullable), `number` (nullable), `text` (nullable) | `UNIQUE` (`response_id`, `question_id`, `option_key`): a row for each option, or one with the number or the text |
| `participation` | `id`, `course_module_id` FK → `activities.course_module` (`CASCADE`), `account_id` FK → `identity.account` (`CASCADE`), `times`, `last_at`, `waiting` | `UNIQUE` (`course_module_id`, `account_id`); `waiting` while something of theirs does |
| `draft` | `course_module_id` FK → `activities.course_module` (`CASCADE`), `account_id` FK → `identity.account` (`CASCADE`), `answers`, `saved_at` | `PRIMARY KEY` (`course_module_id`, `account_id`) |
| `template` | `id`, `scope_id` FK → `access.scope` (`CASCADE`), `name`, `questions`, `created_at` | `UNIQUE` (`scope_id`, `name`) |

`survey.anonymous` follows the setting until somebody answers, and is what counts from then on (RN-262).

## An anonymous response

Every other table of Kampus gives its rows identifiers that carry the moment they were made. Those of `response` and `answer` are random in an anonymous survey, and the response has no moment: in the order they were written, or beside `participation`, they would tell whose each one is. The row of the survey is locked while somebody answers it for the first time, so it does not turn from anonymous to named between what a person read and what they sent.

Whoever knows who has just answered would find their response by reading the survey before and after it, so a new one is written with `waiting` and every query for the results, the responses, the texts and the file leaves it out. `participation.waiting` tells how many people have something waiting without joining them to it. Each response takes, as the last thing of its transaction, a lock of the survey, marks its person and, when three wait, unmarks all of both tables in one statement: of three at once, the last one sees the other two. Once the survey closed for everybody, counting the longest exception, whoever reads it first lets in what was left.

What is added up is read in the database, a statement for each kind of question; the file goes out 500 responses at a time.

## Settings

It has none of the campus.
