---
id: DATA-COURSES
status: accepted
origin: requirements
sourceOfTruth: model
---

# Data model: courses

PostgreSQL schema `courses`, owned by `kampus-courses`, following DEC-014, DEC-021, DEC-022 and DEC-026. Rules refer to the [courses domain model](../../00-domain-model/courses.md). Names are logical; physically the schema carries the installation prefix, `kmp_courses` by default (DEC-039).

![Courses schema](./courses.svg)

## Tables

| Table | Columns | Constraints and indexes |
| --- | --- | --- |
| `category` | `id`, `scope_id` FK → `access.scope` `UNIQUE`, `campus_id` FK → `access.scope`, `parent_id` FK → `category` (`RESTRICT`), `code`, `name`, `description`, `sort_key` text (`C` collation), `visibility`, `visible_from`, `visible_until`, `search_text` (its name and code folded, step 5), `version` | partial `UNIQUE` (`campus_id`, lower(`code`)) where code is set; `UNIQUE` (`campus_id`, `parent_id`, `sort_key`) (`NULLS NOT DISTINCT`); index on `parent_id` |
| `course` | `id`, `scope_id` FK `UNIQUE`, `campus_id`, `category_id` FK → `category` (`RESTRICT`), `short_name`, `full_name`, `code`, `summary`, `layout_code`, `language_code` (nullable: forced language, RN-189; its FK → `i18n.language` arrives with that module), `starts_at`, `ends_at`, `state`, `state_changed_at`, `deletion_due_at`, `visibility`, `visible_from`, `visible_until`, `sort_key` (`C` collation), `search_text` (its names, code and summary folded, step 5), `version` | `UNIQUE` (`campus_id`, lower(`short_name`)); partial `UNIQUE` (`campus_id`, lower(`code`)); `CHECK` `ends_at` > `starts_at`; `CHECK` state in four values; `CHECK` `deletion_due_at` set exactly when the state is `deletion_scheduled`; `UNIQUE` (`category_id`, `sort_key`) |
| `course_layout_setting` | `course_id` FK (`CASCADE`), `layout_code`, `values` jsonb validated by the layout's declared schema | PK (`course_id`, `layout_code`); keeps the settings of each layout used, so switching back restores them (RN-052). Arrives with the first layout plugin that declares settings |
| `course_owner` | `course_id` FK (`CASCADE`), `account_id` FK → `identity.account` (`CASCADE`), `since` | PK (`course_id`, `account_id`) |
| `course_mark` | `course_id` FK (`CASCADE`), `account_id` FK → `identity.account` (`CASCADE`), `starred`, `put_away` | PK (`course_id`, `account_id`); index by `account_id`; a row left with neither mark is deleted (RN-235) |
| `section` | `id`, `scope_id` FK `UNIQUE`, `course_id` FK (`CASCADE`), `parent_id`, `title`, `summary`, `sort_key` (`C` collation), `visibility`, `visible_from`, `visible_until`, `deleted_at`, `version` | `UNIQUE` (`id`, `course_id`); FK (`parent_id`, `course_id`) → `section` (`id`, `course_id`) (`CASCADE`), so a parent is always in the same course; no cycle, since moves go through the scope closure; `UNIQUE` (`course_id`, `parent_id`, `sort_key`) (`NULLS NOT DISTINCT`); index (`course_id`, `parent_id`) |
| `group` | `id`, `course_id` FK (`CASCADE`), `section_id` (nullable), `name`, `code`, `description`, `visibility`, `joining_key_hash`, `version` | `UNIQUE` (`id`, `course_id`); FK (`section_id`, `course_id`) → `section` (`CASCADE`), so the section is of the same course; `UNIQUE` (`course_id`, lower(`name`)); partial `UNIQUE` (`course_id`, lower(`code`)); `CHECK` visibility in four values |
| `group_member` | `group_id` FK → `group` (`CASCADE`), `account_id` FK → `identity.account` (`CASCADE`), `origin` (`manual`, or the name of the module that owns the membership), `added_at` | PK (`group_id`, `account_id`, `origin`): one row per origin, so each origin removes only its own (RN-054); index on `account_id` |
| `group_set` | `id`, `course_id` FK (`CASCADE`), `name`, `code` | `UNIQUE` (`id`, `course_id`); `UNIQUE` (`course_id`, lower(`name`)) |
| `group_set_group` | `set_id`, `group_id`, `course_id` | PK (`set_id`, `group_id`) (RN-058); FK (`set_id`, `course_id`) → `group_set` and FK (`group_id`, `course_id`) → `group` (`CASCADE`), so a set holds only groups of its course |
| `page_template_group` | `template_id` FK → `customise.page_template` (`CASCADE`), `group_id` FK → `group` (`CASCADE`) | PK (`template_id`, `group_id`) (step 4): the course groups a page template reaches, each in the owner of the template; written and read for customisation through its port `Audiences` (RN-224) |
| `page_template_group_set` | `template_id` FK → `customise.page_template` (`CASCADE`), `set_id` FK → `group_set` (`CASCADE`) | PK (`template_id`, `set_id`) (step 4): the group sets whose groups a page template reaches |
| `course_field` | `course_id` FK → `course` (`CASCADE`), `field_id` FK → `customise.field` (`CASCADE`), `field_value_id` FK → `customise.field_value` (`CASCADE`) | PK (`course_id`, `field_id`); `UNIQUE` (`field_value_id`). Links each course to the values of its custom fields (RN-214), so customisation keeps no polymorphic owner; replacing a value deletes the old one and its link with it |
| `catalogue_field` | `id`, `scope_id` FK → `access.scope` (`CASCADE`; a campus or a category), `usage` (`facet`, `card`, `sort`), `field_id` FK → `customise.field` (`CASCADE`, nullable), `attribute` (nullable), `descending`, `position` | `CHECK` exactly one of `field_id` and `attribute`; `CHECK` `attribute` in `category`, `state`, `language`, `code`, `starts`, `ends`, `name`, `newest`; `UNIQUE` (`scope_id`, `usage`, `field_id`) and (`scope_id`, `usage`, `attribute`) (step 5). The facets, fields of a card and orders of a catalogue, each list replacing the one above (RN-232) |
| `saved_search` | `id`, `scope_id` FK → `access.scope` (`CASCADE`; a campus or a category), `code`, `labels` jsonb (`courses.saved_search_labels`: language tag → name), `q`, `states` text[] (nullable), `sort_field_id` FK → `customise.field` (`SET NULL`), `sort_attribute` (nullable), `descending`, `view` (nullable), `size` (nullable), `position`, `created_by` FK → `identity.account` (`SET NULL`), `version`, `created_at`, `updated_at` | `UNIQUE` (`scope_id`, `code`); `CHECK` `states` among the four states; `CHECK` at most one of `sort_field_id` and `sort_attribute`; `CHECK` `sort_attribute` in `name`, `code`, `starts`, `newest`; `CHECK` `view` in `grid`, `list`; `CHECK` `size` > 0 (step 5, RN-233) |
| `saved_search_category` | `search_id` FK → `saved_search` (`CASCADE`), `category_id` FK → `category` (`CASCADE`) | PK (`search_id`, `category_id`): the categories a saved search narrows to; deleting the category takes it out (step 5) |
| `saved_search_choice` | `search_id` FK → `saved_search` (`CASCADE`), `choice_id` FK → `customise.field_choice` (`CASCADE`) | PK (`search_id`, `choice_id`): the choices of custom fields a saved search narrows to; deleting the choice, or its field, takes it out (step 5) |
| `category_reference`, `course_reference`, `section_reference`, `group_reference`, `group_set_reference` | External references of categories, courses, sections, groups and group sets (step 3), in the shape of the [conventions](conventions.md#external-references) | Set with the permission that manages the record; categories and courses are also created or updated by them |
| `course_template` | `id`, `scope_id` FK → `access.scope` (campus or category), `code`, `layout_code`, `sections` jsonb (validated outline), `settings` jsonb (validated) | `UNIQUE` (`scope_id`, `code`). Arrives with customisation (T-C.15); until then a course starts with one untitled section |

Course modules are placed in sections by `kampus-activities`, which owns `activities.course_module (section_id FK → courses.section, sort_key)`; this schema never lists module identifiers (no list in a text column). Group mode is a setting of `kampus-settings`, resolved by scope (RN-057), not a column here. Whether groups are offered at all is the feature flag `courses.groups` of `kampus-customise`.

## Effective visibility (RN-043)

`visibility` is `shown`, `hidden` or `scheduled` (with `visible_from` and `visible_until`). The effective visibility of a node is computed from the node and its ancestors in the scope closure: one query joins the ancestors and requires every one of them to be visible at `now()`. It is cached per scope subtree and invalidated by the `*_updated` and `*_moved` events. Nothing is ever written to the descendants.

## Seeing a course and entering it

Seeing a course in the catalogue opens its card and its door: names, summary, picture, dates, category, owners, public custom fields, the courses to complete first and the ways in. What is inside (sections, course modules, files, groups, the page arranged for it, progress, calendar and grades) is for who **enters** it:

- whoever holds `courses.course.view` in it, which the roles given by taking part and those that manage it allow, and no role a person has only for having an account. Suspending an enrolment takes back its role and with it the entrance. A role given in one section lets into the course and that section, not into its other sections;
- guests, to read only, while a guest way in is open and they hold `courses.guest.view`.

A draft, a course scheduled for deletion or a hidden one is not even seen, except by who sees hidden content or changes the course. Every module asks `Courses::entrance` for one scope, or `Courses::entered_among` for many in a fixed number of queries, and never decides it on its own; `GET /courses/{id}` tells it as `enters` and `guest`.

## Catalogue search (RN-231)

The catalogue is searched on one connection, in a bounded number of queries whatever the size of the campus:

1. The settings (`courses.catalogue_view`, `courses.catalogue_size`, `customise.page_sizes`) are read before the connection is taken.
2. The custom fields that apply, the `catalogue_field` rows of the scopes of the path (for each usage the nearest scope with rows wins) and the saved searches of the path with their categories and choices.
3. For `courses.hidden.view` and `courses.course.update`, access (`granting_in`) checks the campus and every scope below it where the answer may change for the actor, in one query and one check each: a grant whose role allows or forbids the permission somewhere (never the grants of a role that does neither, such as a learner's enrolments), an override of the permission for a role the actor holds (the guest role of a visitor), and a campus. It answers where the permission is allowed and where it is refused below; when none of the scopes that could change the answer of the campus does, the others are not checked.
4. The categories of the campus, built into a tree in memory: the path of each, its folded texts, whether it is shown now, whether the actor sees hidden courses or changes courses in it (the nearest scope of its chain where the permission is allowed, not followed by a deeper one where it is refused) and whether a scope of its chain refuses either.
5. The courses of those categories that match, in one query: a published or archived one shown now with every category above it, or seen hidden; a draft or one scheduled for deletion seen hidden or changed; the scope of the course decides when step 3 names it, and its category otherwise. The folded texts of the course and its categories are `like all` the patterns of the folded words, their wildcards escaped. Categories (with their subcategories), states and languages are filtered here too, keeping the courses that fail at most one of them, which the disjunctive facets of step 7 count. Own attributes are ordered in SQL, names with the ICU collation of the reader's language when the database has one (the names are read once from `pg_collation`). At most 50 000 courses are resolved: the query asks for one more, and when it comes the answer says `truncated`, its total, facets and pages covering only the first 50 000.
6. The values of the custom fields that facets, filters and orders need, through `course_field` and one bulk read of customisation.
7. In memory: the courses that fail a category, state or language and the choices of custom fields are filtered out, each facet is counted over the courses that match every other facet, a custom field is ordered (empty values last) and the page is cut.
8. The page is read whole with the values of its card. A hidden course or a draft on it is checked once more only when its chain, its categories and its own scope, passes through a scope where step 3 found the permission refused.

There is no `unaccent` nor trigram index: each course and category keeps its own texts folded (lower case, decomposed, without marks) in `search_text`, written in the transaction of each change, and a course is found by the texts of the categories above it joined when it is searched, so moving or renaming a category rewrites only its own row. Step 5 folds the rows that existed before it.

## Ordering (RN-045, RN-046)

`sort_key` is a fractional index: a short text that sorts between its neighbours, so inserting or moving one node writes only that node. Keys are rebalanced, rarely, by a job that rewrites the keys of one parent in one transaction.

## Anti-patterns avoided (DEC-014)

| Avoided | How |
| --- | --- |
| Section position used as identity, renumbered on every move | Stable ids and fractional sort keys |
| List of module ids in a text column | Course modules reference their section |
| Visibility copied down with a one-level undo | Own visibility per node, effective visibility computed |
| Global sort order with limits per category | Order local to each parent |
| Format options as name and text value rows with a sentinel for "the course" | Typed layout settings validated by the layout's schema, per course |
| Group names unique only in forms; duplicate links in group sets | Unique constraints |
| Deletion right derived from the event log | Course owners as data, with a permission |

## Sort keys

Sort keys are texts of the 62 ASCII digits and letters, compared byte by byte (`C` collation), so the database and the service agree on their order whatever the collation of the installation. A key never ends with its smallest digit, so there is always a key between two others; `kampus_courses::support::sort_key` computes them.
