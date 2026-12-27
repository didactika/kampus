---
id: DESIGN-PLUGINS-ACTIVITY
status: accepted
---

# Activity plugins

An activity is what a course holds in its sections: something people do, such as a poll, or something they read or open. Every type of activity that is not one of the two materials of the core (a page of text and a file, in `activities`) is a plugin of this type, those of Kampus too (`folder`, `link` and `label` among them, which are short ones to read first), in `crates/activity/plugins/<name>`, built on `kampus-activity`. The [plugins guide](./README.md) has the rules every plugin keeps.

## What the core does, and what the plugin does

| The core | The plugin |
|---|---|
| Course modules: their title, place, visibility, conditions, exceptions, recycle bin, references | The settings each of its course modules keeps, by declaration |
| The moments of their life, one transaction each: created, changed, copied, started again, deleted, exported, imported | What happens then to what it keeps in tables of its own, in that transaction |
| The text teachers write with pictures and files inside, and those files | The setting it is written in |
| The picker of the editor of a course and the dialog of a course module, with a field per declared setting | The name, the icon and the texts of its settings |
| The page of the activity: title, course, dates and limits, what a person still needs, completion, previous and next | What is inside: its view, and the pages of its own beside it, such as what people handed in |
| Progress: opening it and the mark by hand, handing in, being graded | Its own rules of progress, when it has any, and telling `progress` when a person meets them |
| Grade items, made from its declaration and named after the course module; the calendar | The grades it sends to `records`, and the dates among its settings (`opens_at`, `due_at`, `cutoff_at`, `closes_at`), which the calendar, the exceptions and the page read by those names |

## Structure

```text
crates/activity/plugins/<name>/
├── Cargo.toml                       kampus-activity-<name>, kind module; depends on kampus-common, kampus-db,
│                                    kampus-module, kampus-activity and the core modules it uses
├── version.toml                     [requires]: activities, and the core modules it uses
├── src/settings/activities.rs       ACTIVITY_TYPES: its one declaration (below)
├── src/                             its tables, service, permissions and routes, when what people do is kept
├── tests/unit/conformance.rs        kampus_activity::conformance::problems(&MODULE) is empty
├── tests/integration/contract.rs    the kit of crates/activity/tests/support, on the whole platform
└── web/
    ├── package.json                 @kampus/activity-<name>, exports ./src/index.ts
    ├── src/index.ts                 export const activity: ActivityPlugin = { code: "activity_<name>", render, pages }
    ├── icons/<icon>.svg             its icon, `activity_<name>.<icon>`, unless it uses one of the client
    └── strings/en.json, es.json     activity_<name>.name, activity_<name>.about, activity_<name>.setting.<key>
```

The type has the code of its plugin. A plugin with several types is several plugins.

## The declaration

```rust
pub const ACTIVITY_TYPES: &[ActivityTypeDeclaration] = &[ActivityTypeDeclaration {
    code: crate::module::NAME,
    kind: ActivityKind::Activity,
    summary: "A question with options, each person votes once",
    icon: "activity_poll.ballot",
    features: &[feature::COPY, feature::EXCEPTIONS, feature::SUBMISSIONS],
    settings: &[
        ActivitySetting { key: "question", kind: ValueKind::Content { max: 20_000 } },
        ActivitySetting { key: "options", kind: ValueKind::Rows { max: 50, fields: OPTION } },
        ActivitySetting { key: "closes_at", kind: ValueKind::Instant },
    ],
    hooks: CourseModuleHooks {
        reset: Some(crate::service::life::reset),
        export: Some(crate::service::life::export),
        import: Some(crate::service::life::import),
        ..CourseModuleHooks::NONE
    },
    summarise: Some(SummaryDeclaration { review: VIEW_ANSWERS, read: crate::service::summary::read }),
    ..ActivityTypeDeclaration::EMPTY
}];
```

`EMPTY` gives what is not named, so a type goes on compiling when the contract grows. `contract` is the version it was written for: a build refuses one that is newer than itself.

### What it supports

| Feature | The core then |
|---|---|
| `copy` | Copies its course modules: settings, files in its texts, permissions, grade items and rules of progress (RN-237) |
| `files` | Keeps the file of a material |
| `exceptions` | Lets a teacher move its dates and limits for a person or a group |
| `submissions` | Offers *handed in* among the rules of progress |
| `grading` | Makes its grade items and offers *graded* and *passed* |
| `groups` | Offers how its groups work: none, separate or visible (`courses.group_mode`) |
| `inline` | Shows its first setting of kind `Content` in the content of the course, without a page of its own (RN-244). The plugin draws nothing there |

### Settings

A setting is checked by its kind, wherever it comes from, and the editor draws its field.

| Kind | Holds | Field |
|---|---|---|
| `Boolean`, `Choice`, `Integer`, `Text` | As in the settings of a scope | A switch, a list, a number, one or several lines |
| `Decimal { min, max, default }` | A number with two decimals at most, such as a grade | A number |
| `Instant` | A date with its time, or none | Date and time, in the time zone of the person |
| `RichText { max }` | Text with format, without files | The editor |
| `Content { max }` | Text with headings, tables, pictures, media and files (RN-239) | The editor, with pictures and files |
| `Rows { max, fields }` | A list, each row with the same fields and an `id` it keeps (RN-241) | Rows to add, order and remove |

`opens_at`, `due_at`, `cutoff_at` and `closes_at` are instants; `time_limit_seconds` and `attempts` are whole numbers from 0, which is without a limit. `Values::window` says whether a moment is before, inside or after them.

The editor shows them in groups: what the type is about, its dates and its grade, by the names above and `max_grade`, `pass_grade` and `grade_…`. The keys in `more` are those few people change: they wait closed under *More options*, which opens when one of them is not valid.

### Grades

`grades` names each grade: its number, the setting with its highest grade and the one with the grade that passes. `records` adds them with the course module and keeps them in step with its title and settings (RN-240); the type only sends grades, with `Records::submit_activity_grades_in`, many people in one statement.

## The moments of a course module

| Hook | Runs | A type does |
|---|---|---|
| `created` | After one was added, also by a copy or an import | Makes the rows its tables need |
| `updated` | After its title or settings changed | Follows them, and refuses with an error what people did not allow: `before` has the settings as they were |
| `copied` | After `created`, for a copy | Copies what teachers prepared in its tables, never what people did |
| `reset` | When a teacher starts it again | Deletes what people did (RN-236) |
| `deleted` | Before it is removed for good | What a foreign key with `CASCADE` does not reach |
| `export`, `import` | For a copy of a course that another campus reads | Writes and reads what teachers prepared, in the version `format` (RN-238) |
| `people` | After them, when the people go too | Writes and reads what people did, a part at a time |

Each receives the connection of the transaction and does everything on it: an error undoes the whole change (RN-235). `records` and `progress` have the same hooks in `Module.course_modules`, for any course module, so a type exports neither grades nor progress.

In an export every identifier of a person, a group, a file or a course module stays as it was, and `import` asks `identities` what it is in the new place. What is not there did not come: an answer of a person who did not come is left out, not an error.

What people did may be millions of rows, so it is never whole in memory nor in one transaction. `people` holds an `export` and an `import` of parts: the first gives some rows and where the next part starts, the second brings one in. `Activities::export_people` gives the parts of the type and then those of the modules that keep something of people, and `import_people` brings each into the course module that came before, with the same `identities`. A part names the rows of those before by `Identities::ROW`.

### Tables of its own

A type that keeps rows says which tables go with a course module and what their columns name, and `kampus_activity::rows` does the hooks, each as `Some(|copy| KEPT.copied(copy))`:

```rust
pub const KEPT: KeptRows = KeptRows {
    plugin: crate::module::NAME,
    tables: &[BOARD, CARD, VOTE],
    instance: Some(Instance { table: "board", follows: &[("name", Follows::Title(255))], starts: &[] }),
};

const VOTE: KeptTable = KeptTable {
    name: "vote",
    by: "card_id",
    people: true,
    columns: &[
        KeptColumn::of("card_id", Holds::Row("card")),
        KeptColumn::of("account_id", Holds::Known(Identities::ACCOUNT)),
    ],
};
```

- `by` is the column that says which course module a row goes with: one that names it, or a row that goes with it. A table comes after those it refers to; what names a row of a later one is written when both are there.
- `people` marks what people did: it stays out of a copy, goes away when the course module starts again and is taken out only with the people, two thousand rows at a time (`KEPT.export_people`, `KEPT.import_people`).
- Each row has an identifier of its own in the new place, and its columns what they named there: a row of the tables, the course, or a person, a group, a file or a course module by `identities`. A row that needs something that did not come is left out with those that need it, and one that may be without it forgets it.
- A column with a file says of which area of the plugin (`Holds::File(AREA)`): a copy has a file of its own, counted where the copy is, and one that is brought in is attached to its row. The area names the table and the column in its `owner`, so a file goes when its row does.
- A column with a text of whoever teaches says what its place is called (`Holds::Content("question")` is the place `question:<id of the row>`, the one the service gave to `Activities::keep_content_in`): the files it names go with it.
- Whatever the number of rows, their files are copied or attached in the same few statements. A service does the same with `Files::attach_among_in` and `Files::copy_attached_among_in`.
- A column that is not declared goes nowhere: neither in a copy, where it has what the database gives it, nor in an export.
- `instance` is the table with one row for each course module, made with it, whose columns follow its title and its settings.

A type whose rows need more than that, such as a limit an export may not pass, writes its own hook and calls these from it.

## Text with files

A setting of kind `Content` needs nothing else. The files are named in the text as `kampus-file:<id>`; `activities` keeps which course module owns each, takes in new ones from the area `activities.content`, lets go of those no longer named, copies them with the course module and gives them to whoever may open it. In the view, `<Content html={…} />` shows it with a link for each file, all asked in one request (`POST /api/v1/files/links`). Text written by learners is never `Content`: it is `RichText`, and its files go beside it, in an area of the plugin.

## What people do

| When | The service calls |
|---|---|
| Anything of a course module is read or changed | `Activities::opened(actor, id, NAME, services)`: the course module as the caller sees it, with their permission to open it checked |
| It needs the dates and limits of the person | `Activities::effective_values(module, account)` and `Values::window` |
| It says who reads the files it keeps | `Activities::readable_by`: whoever sees the course module and meets its conditions |
| It looks at the work of others | `Activities::reviewed`: all of them, or those of the groups of whoever looks when groups are separate |
| It lists the people of a course module | `kampus_activity::people::Roster`: by name and in pages, with who is expected, who took part and who is missing, by a search, a group and whether they did |
| A person hands in, or takes it back | `Progress::notify_submission_in`, `withdraw_submission_in`, in its transaction |
| A teacher does it for many people | `Progress::set_submitted_in`, in its transaction; a job evaluates them |
| It tells many people the same, as a reminder does | `Notify::notify_people`, in one statement and once for each cause; `Roster::missing` gives who |
| It tells people of something others did, as a forum does | `Activities::admitted` first: of some people, those who open the course module now, so nobody is told of what they would not find |
| A grade is given | `Records::submit_activity_grades_in`, in its transaction |

A notification of a type carries `about` (the title of the activity), `course_name`, `course` and `module`, so it says what it is about and opens it. With `asked`, an object of texts, the page of the activity opens with them in its address, at what the notification tells of.

## The list of the activities of a course

`summarise` tells, for all the course modules of the type at once, where the person stands and, where they hold the permission `review`, how many people handed something in and how many wait to be graded (RN-242). `GET /api/v1/activities/courses/{course}/overview` gives it with the dates that apply to the person.

## Who took part

A type says who took part in a course module with `taking_part`, and the reports of the course tell it (RN-329). Without it they say who opened it, by that name, since opening is not taking part. A type whose work is one of its tables says which one:

```rust
const HANDED_IN: TookPart = TookPart {
    table: "submission",
    account: "account_id",
    at: "handed_in_at",
    only: Some(("state", "submitted")),
};

taking_part: Some(TakingPartDeclaration {
    review: SUBMISSIONS_VIEW,
    take_part: SUBMIT,
    read: |ask| Box::pin(KEPT.took_part(&HANDED_IN, ask)),
}),
```

A type that promised in one of its course modules that nobody is told, as an anonymous survey, answers `None` for it, and the report says who opened it.

`review` and `take_part` are the two permissions of the list of its people (`Roster`): who looks at them, and who is expected. The report lists them by name with that same list, so it says of each person what the page of the activity says.

## The page of an activity

`/courses/{course}/activities/{module}` is the same for every type. The content of the course links to it, and so may anything that knows the course module. Around it are the head, the tabs and the index of the course. It shows, in order: the title with the icon and the name of the type, the tabs of the activity, the state of the person and the dates and limits **as they apply to them** (with their exceptions), the view of the type, and the activities before and after in the order of the content.

- Whoever does not see the course module, because it is hidden or its conditions hide it, finds no page.
- Whoever sees it and may not open it yet reads what they still need, condition by condition, from `GET /api/v1/activities/course-modules/{id}/requirements`. The view of the type is not rendered, and the API keeps its settings from them.
- Opening the page notes the view, which may complete the activity. It is noted in the browser, so a page read ahead is no visit. [Seen as another role](./README.md#seen-as-another-role) it is not noted, and the mark by hand cannot be pressed.
- A view that fails says so in its place, and the frame stays. A type the client does not have says that it is not available.

## The view

The view is a server component that receives `ActivityPageProps`: the course, the course module, its settings by key, the state of the person, the language of the reader and, in `asked`, the parameters of the address, so that a view may show the part of it a link names. What it holds that answers a click is a client component, which asks the routes of the plugin through `@kampus/web/host/client`, where the parts of the client that a type may use are too: the fields, the menu of a row (`ItemMenu`), the way to send files. It draws no title of its own: the page has it. A list of people is shown a page at a time with `usePagedRead`: the server component reads the first page at the address `listAddress` gives, and the client component the others at the same one, with what is searched kept in the address of the page by `useAddress`.

The pages of an activity know every type, so what works in the browser comes with `next/dynamic`, from a client file of the plugin (`web/src/lazy.ts`), and never straight from a server component: with it, the code of a type comes only to the pages that show it. `tools/repo-check` looks at it.

## Pages of its own

What does not fit in the view goes in a page of its own: what people handed in, the questions of a quiz, its results. A plugin gives them in `pages`, and the client serves each at `/courses/{course}/activities/{module}/{code}`, inside the same frame, as a tab after the one of the activity:

```ts
export const activity: ActivityPlugin = {
  code: "activity_poll",
  render: PollView,
  pages: [{ code: "answers", label: "activity_poll.page.answers", icon: "inbox", offered: ({ module }) => mayRead(module.id), render: Answers }],
};
```

| Field | Rule |
|---|---|
| `code` | Its part of the address: lower case, digits and dashes, one of a kind in the type, and none of those of the client: `settings`, `permissions`, `exceptions` and `history` |
| `label` | The key of its name in the strings of the plugin, one or two words: the text of the tab and the title of the page |
| `icon` | An icon of the client or of the plugin |
| `offered(props)` | Whether the person has it, asked on the server for each visit. Who does not finds neither the tab nor the page (404). It only decides what is shown: the routes behind the page check the permission again. A page that cannot tell is not offered |
| `render(props)` | A server component that receives `ActivityPageProps`: what the view receives and, in `asked`, the parameters of the address, where the page keeps its search, its filters and the person shown |

- The pages are offered once the person may open the activity; before that there is only what they still need.
- `activityHref(course, module, page)` gives their address, on the server and in the browser.
- A page that fails says so in its place, as the view does, and the tabs stay.
- The settings of the activity, its permissions, its exceptions and the grades given in it are pages of the client: a plugin declares its settings and never draws a page for them. The settings are a tab for whoever manages activities; the others are under *More*. The exceptions are offered when the type declares `exceptions` among its features and the activity sets a date, a time limit or a number of attempts; the grades, when it has a grade record.

A type of condition a plugin adds is told to people by the text `<kind>.condition`, filled in with the parameters of the condition.

## Checklist

1. The declaration passes the conformance rules, and `tests/unit/conformance.rs` runs them; `tests/integration/contract.rs` gives the kit its settings, what a person does in it and what they read, with `kampus-files` among the `dev-dependencies` of the crate, and the kit checks visibility, conditions, permissions, being seen as another role, privacy, copy, starting again, the bin and the round trip of an export.
2. Every route of the plugin asks `activities` for the course module as the caller sees it before it answers anything of it, so conditions and visibility hold there too.
3. What people do in it is exported and erased by its privacy handler.
4. The view and every page of its own read well empty, for whoever teaches and whoever learns, in light and dark and on a narrow screen.
5. What it refuses is told in the words of `activity_<name>.refused.<code>`, without its name in the code (`activity_choice.option_chosen` is `activity_choice.refused.option_chosen`); one of a setting names it as `settings.<key>` and is told under its field too.
6. Its strings exist in every language of the repository: `activity_<name>.name`, `.about`, `.setting.<key>` with its `.hint`, `.choice.<key>.<option>`, `.setting.<rows>.<field>` and `.rule.<rule>`.
7. `tools/repo-check` is green: folder, package, imports, and what works in the browser brought apart.
