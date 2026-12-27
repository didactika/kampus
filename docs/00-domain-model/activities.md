---
id: DOM-ACTIVITIES
status: accepted
origin: requirements
sourceOfTruth: model
---

# Activities: course modules, access conditions, exceptions

Module `kampus-activities` (level 4, [architecture](../03-design/architecture.md#modules)). Every activity and material is a **course module** placed in a section; its behaviour comes from an **activity type** plugin that fulfils one typed contract. Access is restricted by **access conditions**, and dates, attempts and time limits can be changed per person or group by **exceptions** (RF-054). Requirements RF-050 to RF-054; decisions DEC-044 to DEC-047, DEC-094 and DEC-121.

![Activities domain model](./activities.svg)

## Entities

| Entity | Level | Definition | Key attributes |
| --- | --- | --- | --- |
| Activity type | 2 | A plugin that implements the activity contract: material or activity, declared features, settings schema, UI module | code, kind, contract version, features |
| Course module | 1 | One activity or material placed in a section; a scope of its own | scope, section, type, sort key, title, visibility, show on course page, deleted state |
| Activity feature | 3 | What a type supports: grading, progress rules, groups, exceptions, copying, reset, export | code |
| Access condition | 2 | A rule that must hold for a person to open a course module or a section: date window, grade, progress, group, profile field, other activity, combined with all / any / not | kind, typed target, parameters, parent |
| Exception | 1 | A change of dates, attempts or time limit for one person or one group, on one course module | course module, person or group, opens, closes, due, cut-off, time limit, attempts, reason |
| Exception precedence | 3 | How exceptions combine: a person's exception wins over group ones setting by setting; among groups, the most generous value | rule |
| Rows of a type | 3 | A list a type keeps in one setting, such as the options of a choice: each row has an identifier that never changes and the fields its type declares | setting, row identifier, fields |
| Text with files | 3 | Text a teacher writes in any type, with pictures, media and files inside, named by their identifier and owned by the course module | setting, files |
| Export | 3 | What a course module keeps, taken out in a neutral form with a version for each part, to be brought into another course or campus | contract version, parts, files, identities |
| Visit | 2 | That a person opened a course or one of its activities on a day of the campus: the first time, the last and how many | person, course, course module, day, first, last, times |
| Recycle bin item | 3 | A deleted course module or section kept until the bin expires, with its state | entity, deleted by, deleted at, state, error |

## Business rules

| ID | Rule |
| --- | --- |
| RN-075 | An activity type is a plugin implementing the versioned activity contract (DEC-044): create, update, copy, reset, delete its instance data; declare its features, settings schema, permissions, events, grade items and progress rules. |
| RN-076 | A course module belongs to one section and has its own scope under it; its order is a sort key in the section (DEC-035). |
| RN-077 | Creating a course module and its type's instance data is **one transaction**; so are update, copy and move. A failure leaves nothing half created. |
| RN-078 | Every creation path (interface, API, import, copy) calls the same service with the same defaults: settings inherited down the scopes (DEC-008) and progress defaults (RN-117). |
| RN-079 | A course module's visibility is its own setting (shown, hidden, scheduled) and its effective visibility includes its section and course (DEC-034). "Shown on the course page" is separate from "available". |
| RN-080 | Access conditions are typed rows: each condition points to what it depends on by a foreign key (another course module, a grade record, a group, a profile field); a tree of all / any / not combines them (DEC-045). |
| RN-081 | Deleting what a condition depends on is refused while the condition exists, unless the person chooses to remove or rewrite the condition in the same operation. |
| RN-082 | A condition of an unknown or disabled type makes the course module **unavailable** and is reported to the teacher; it never makes it silently available. |
| RN-083 | Conditions on a section apply to every course module of the section and its subsections. |
| RN-084 | Any activity type that declares dates, attempts, time limits or submissions supports **exceptions**, through one model, one screen and one API endpoint (RF-054, DEC-046). A course module takes them only when it limits something an exception changes (a date, a time limit, a number of attempts): one that is not graded and has no dates or limits needs none and is not offered them, and an exception moves only what its course module limits, never adding a date or a limit the others do not have. The one it may add is the last moment to hand in, in a type that has one, so that handing in is closed for one person (DEC-112). |
| RN-085 | An exception targets a person **or** a group, never both; there is at most one exception per course module and person, and one per course module and group (constraints). |
| RN-086 | Effective values for a person: their own exception wins, setting by setting; otherwise, among the groups they belong to, the most generous value of each setting; otherwise the course module's value. The same resolver is used by the activity, the calendar, the course page and notifications. |
| RN-087 | Deleting a group deletes its exceptions by cascade, with an event. |
| RN-088 | Deleting a course module moves it to the course recycle bin in one transaction; its owned data is deleted by cascade when the bin item expires (default 30 days); restoring puts it back in its original section and position when they still exist. |
| RN-089 | A deletion that fails is a visible state of the bin item, with its reason; teachers can retry or restore it, and it stays in the dead-letter list until resolved. |
| RN-090 | Copying a course module (within a course or to another) is an operation of the contract; permission overrides are copied through the access service and recorded. |
| RN-091 | A change to a course module invalidates only the caches of that course module and its scope, not the whole course. |
| RN-092 | Course modules are shown to a person when visible and available; unavailable ones may be shown with the reason when the teacher allows it. |
| RN-235 | Whatever a type, or another module such as records and progress, does when a course module is created, changed, copied, started again, deleted, exported or imported runs in the transaction of that change: if any of it fails, nothing happened (DEC-094). |
| RN-236 | **Starting again**: a course module can be started again in one operation. What people did in it goes: what they handed in, their grades and the history of them, their progress and what was decided of it by hand. What teachers prepared stays: settings, files, conditions, exceptions and permissions. A locked grade refuses it. |
| RN-237 | A copy takes the settings, the files in its texts as files of its own, what its scope sets, its permissions, its grade items and its progress rules; it takes nothing of what people did. A permission that restricts always goes with it; one that allows goes only when whoever copies may give it in the place of the copy. The conditions go when the copy stays in the course. |
| RN-238 | An export is neutral and versioned: no name of a table, every identifier translated by a map when it is brought in, and one part with its own format for each module that keeps something. A part written in a newer format than the one this build reads is refused, naming it. What people did goes in it only when asked. |
| RN-239 | Text a teacher writes holds its files by identifier, never by address. The course module owns them: whoever may open it reads them, a file nobody names in the text is let go, and only files the writer uploaded for it, or that the course module already had, are accepted. |
| RN-240 | A type declares the grades it gives. Their records are added with the course module, take its title, its highest and passing grade, and stop being graded when the highest grade is 0. |
| RN-241 | A row of a setting keeps its identifier when its text or its place changes, so what people chose stays tied to it; one without identifier receives it when it is saved, and two rows never share one. |
| RN-242 | The list of the activities of a course tells of each what applies to the person (dates and limits), where they stand and, to whoever looks at the work of others, how many handed something in and how many wait to be graded, counting only people whose work they may see. |
| RN-243 | The rules that complete an activity are those its type supports: being opened and by hand for any with a page, handing in for those that take work, being graded and passing for those that give grades; others are neither offered nor accepted. |
| RN-320 | **Visits**: a person who takes part in a course or runs it leaves a visit when they open it, and another when they open one of its activities: one for each place and day, with the first time, the last and how many. A guest leaves none, nor does whoever sees the campus as another role, and an account that is imported has not come in. Opened again within a minute it is the same visit. Reading a page never waits for its visit to be written, nor fails with it. |
| RN-321 | The day of a visit is the one of the time zone of the campus (RN-325), whatever the zone of the person who came in or of the one who reads it. |
| RN-322 | Whoever has `activities.visits.view` in a course sees when others were in it; in separate groups, without `courses.groups.access_all`, only those of their own groups. Visits are counted since the version that brought them: of whoever has none, the campus says that nothing is recorded since that day, and never that they did not come in. |
| RN-323 | Each campus keeps visits as long as it says (`activities.visit_retention_days`, a year from the start; with 0 they are not removed for their age), and a daily job removes the older ones. The last time a person was in a course stays while they take part in it; once they do not, it goes too when it is older than that. Deleting an account deletes all its visits. |
| RN-337 | Whoever sees the people of a course (`enrol.enrolment.read`) sees who is in it **now**: those who take part in it and opened something of it within the last five minutes, by name, without themselves and, in separate groups, without those of other groups. A person may choose not to be told of (`activities.shown_online`, on from the start): they are then neither in the list nor in how many there are. |

## Main flows

- **Add an activity** (UC-021): pick a type, fill its settings, place it in a section.
- **Restrict access** (UC-022): build the condition tree with typed conditions.
- **Grant an exception** (UC-023): for a person or a group, with the effective values previewed.
- **Copy or move an activity** (UC-024).
- **Start an activity again** (UC-061): what people did goes, what teachers prepared stays.
- **Delete and restore an activity** (UC-025): through the recycle bin.

## Lifecycles

- **Course module:** created → shown / hidden / scheduled → moved, copied or started again → deleted to the bin → restored, or purged when the bin item expires (or failed, then retried).
- **Exception:** created → changed → removed (or removed with its group).

- **Visit:** left when a place is first opened in a day → brought up to date while it is opened again that day → removed after the time the campus keeps it, or with the account.

## Customisation (DEC-008)

| What | Where |
| --- | --- |
| Default settings of each activity type | Campus, category, course, section |
| Which activity types are enabled | Campus, category |
| Bin retention | Campus |
| How long visits are kept | Platform, campus |
| Whether the person is told among those who are online | Person |
| Names of activity types | Terminology layer |

## Contracts

| Kind | Items |
| --- | --- |
| Activity contract (plugins) | `ActivityTypeDeclaration` of `kampus-module` (DEC-094), and its WIT form for installable plugins (DEC-003): work at each moment of the life of a course module, features, settings, grade items, what it tells in the list of the course, UI module |
| Service API | `add`, `update`, `move`, `copy`, `delete`, `restore`, `reset_module`, `opened`, `readable_by`, `overview`, `export_module`, `export_people`, `import_module`, `import_people`, `available_to`, `conditions`, `set_conditions`, `effective_values`, `set_exception`, `remove_exception`, `visit_course`, `visited`, `last_visits`, `visits_since`, `purge_visits`, `online`, `openable_among` |
| Events | `activities.module_created`, `activities.module_updated`, `activities.module_moved`, `activities.module_reset`, `activities.module_deleted`, `activities.module_restored`, `activities.module_purged`, `activities.conditions_changed`, `activities.exception_changed` |
| API | [activities.openapi.yaml](../03-design/api/activities.openapi.yaml) |
| Permissions | `activities.module.add`, `activities.module.update`, `activities.module.delete`, `activities.module.view_hidden`, `activities.conditions.manage`, `activities.conditions.ignore`, `activities.exception.manage`, `activities.visits.view` |
| Data | [activities data model](../03-design/data-model/activities.md) |

## Open questions

| ID | Question | Blocks |
| --- | --- | --- |
| | None | |
