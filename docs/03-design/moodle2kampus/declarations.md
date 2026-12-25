---
id: DESIGN-MOODLE2KAMPUS-DECLARATIONS
status: accepted
origin: requirements
sourceOfTruth: model
---

# Declarations: what each one becomes

What a plugin declares is translated whole by [moodle2kampus](./README.md), without a person: each translator reads one kind of declaration and adds to the model, and says in a note what is not the same as it was. A note is of three kinds: something **to check**, something **to do** and something **left out**, always with the file and the line it is about.

| In the plugin | In the model | Rules |
| --- | --- | --- |
| `version.php`, `README.md`, headers | Who it is: name, version, maturity, licence, who holds its rights | A type without equal keeps its type in its name (`local_tool_sweep`), so that two plugins stay apart. The licence and the holders go to the notice of every file, which says that it was converted and when. Without a licence in its files, it is a thing to do before using it |
| `db/install.xml` | Tables | [Tables](#tables) |
| `db/upgrade.php` | Notes, or upgrade steps | A campus where the plugin is new has no old tables: the first step makes those of now, and the changes are told. Converted again from a version on, each later version is a step of its own. What changed rows is told and never done alone |
| `db/access.php` | Permissions, with the roles of a new campus that hold them | `CAP_PREVENT` is a denial and `CAP_PROHIBIT` a final one. Those for adding a block or an activity are left out: the core asks its own |
| `db/services.php` and its classes | Operations of the API with their types | What reads and takes only simple values is a `GET`; anything else, a `POST`. A whole number that names a row is an identifier, and one that names an instant is an instant. What cannot be read is any JSON, and is told |
| `lang/*` | `strings/<language>.json` | `{$a}` is `{value}` and `{$a->name}` is `{name}`; a pair of texts for one and for several is one with its plurals; marks of HTML are taken out. The texts the client looks for (`<code>.permission`, `.event`, `.job`, `.notification`, `.setting.*`) are named so. What a language lacks is read in English and told |
| Classes of events | Events, with the fields each is published with | One that names a person who is not who did it carries personal data; one that only says that somebody looked is not kept in the activity log |
| `db/events.php` | Listeners of the event that says the same | The table of equivalences says which (`event:class`). Listeners run after the change, in the background and perhaps twice |
| `db/tasks.php`, tasks done once | Jobs and their schedules, in UTC | One at random has a fixed time; one that was off has no schedule |
| `settings.php` | Settings of the campus | A secret is not a setting: it is told |
| `db/messages.php` | Types of notification, with the channels that were on | |
| `db/caches.php` | Places in the cache of the process | One that was of a person or of a request asks for its keys |
| The provider of privacy | What is exported and erased of each person | Every table that names a person is, said or not |
| The form of a block, an activity or a format | The settings of the widget, the activity or the outline | In an activity, a date is an instant, an editor and its introduction are content with files, and its dates and limits have the names the core reads (`opens_at`, `due_at`, `cutoff_at`, `closes_at`, `time_limit_seconds`, `attempts`). What has one of those names and another kind of value is called `<name>_value` |
| What an activity says it supports | The features of its type, and its grade in `grades` | The highest grade is the setting `grade` and the one that passes `grade_pass`. It has exceptions when a date or a limit can be moved |
| `templates/*` | Views | [Views](#views) |

## Tables

- Every table has an `id` of type UUID, given by whoever writes the row, and the column names of Kampus: `userid` is `account_id`, `timecreated` is `created_at`.
- A number is what its name and its length say: an instant when it was one in seconds, yes or no when it had one digit and the code of the plugin only uses it so: it asks whether it is there, or compares it with 0 and 1 or gives it one of them. One digit that keeps a mode, or that the code says nothing of, is a number, and it is told. Zero in an instant or in a reference meant that there was none, and is empty now.
- What names a row has a real foreign key: because the plugin declared it, or because its name is one of those the platform always uses. The row goes with what it names when it cannot be without it, and forgets it otherwise. What refers to a table of another plugin, or does not say of which, is kept without one and told.
- Each new foreign key comes with the query that lists the rows that would break it, for whoever brings data.
- A unique index is the natural key of the table. The format of a text is left out: rich text has one format, HTML that the server cleans.
- Tables that refer to each other are made first and joined after.
- A test of the converted plugin runs the rules every schema keeps.

## What goes with a course module

An activity gets the hooks of its type for what it keeps in tables, declared in `src/db/kept.rs` ([tables of its own](../plugins/activity.md#tables-of-its-own)):

- In the plugin a course module names its row; in Kampus the row names its course module, so the table with the name of the plugin has a `course_module_id` of its own. That row is made with the course module, and what has the name of a setting, its title and the instant it changed follow it.
- A table goes with a course module when it names one, or a row of another table that does. A field with the name of a table of the plugin, with or without `id` after it, names a row of it although no key says so. A table that names neither is told: its rows are not copied, taken out nor brought in.
- What people did is what names a person, but for who wrote the row, and what hangs from it. The rest is what teachers prepared. The report lists both, for somebody to check.
- What names something only its campus has, such as a role or a scope, is told: it stays the same in a copy, and does not go to another campus.

## Views

A template is a tree of what it shows (headings, texts, lists, tables, links, buttons, badges, notices, icons), with the elements of the design system in place of its tags and classes. From it, a native plugin gets a component of React with the type of its data, read from the example its template gives or from how it uses each value, and an installable one gets the same tree as a document. What cannot be turned is said where it was: pictures and media, forms, what a script did, the views of the platform, a link to a page of the plugin, which waits for its address.

## The two forms

| | Native | Installable |
| --- | --- | --- |
| What is written | A crate with the [structure of every plugin](../plugins/README.md), its web package and the test of its type | `kampus-plugin.toml`, `strings/` and the views as documents |
| Tables | Upgrade steps of the neutral schema | The migrations of the manifest |
| API | Routes with their operations, for the contract | None: its pages and their actions take their place |
| Notifications, caches, denials to a role | Declared | An installed plugin cannot declare them: each is told, with what does the same |
| What goes with a course module | The hooks of its type, over its tables | None: an activity is not one of the types it has |
| Types | Widget, activity, outline and local | Widget and local; the others are told |

What a manifest cannot say is written the nearest way and told: a job runs every five minutes at most, an index takes five columns, and a default is a text, a whole number, or yes or no.

A converted native plugin compiles as it is written, and what nobody has written yet answers `unavailable` with the code `<component>.not_written`. The three plugins in `tools/moodle2kampus/tests/expected/native` are what the converter writes today for three invented ones: they are crates of the build, so each change of Kampus that breaks what the converter writes breaks its tests. The manifest of an installable one is read by the host itself in the tests.
