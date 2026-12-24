---
id: DESIGN-PLUGINS-ACTIVITY
status: accepted
---

# Activity plugins

An activity is what a course holds in its sections: something people do, such as a poll, or something they read or open. Every type of activity that is not one of the two materials of the core (a page of text and a file, in `activities`) is a plugin of this type, in `crates/activity/plugins/<name>`, built on `kampus-activity`. The [plugins guide](./README.md) has the rules every plugin keeps.

## What the core does, and what the plugin does

| The core | The plugin |
|---|---|
| Course modules: their title, place, visibility, conditions, exceptions, recycle bin, references | The settings each of its course modules keeps, by declaration |
| The picker of the editor of a course and the dialog of a course module, with a field per declared setting | The name, the icon and the texts of its settings |
| The page of the activity: title, course, dates and limits, what a person still needs, completion, previous and next | What is inside: its view, and the pages of its own beside it, such as what people handed in |
| Progress: opening it and the mark by hand | Its own rules of progress, when it has any, and telling `progress` when a person meets them |
| Grades and calendar | What it sends to `records`, and the dates among its settings (`opens_at`, `due_at`, `cutoff_at`, `closes_at`), which the calendar, the exceptions and the page read by those names |

## Structure

```text
crates/activity/plugins/<name>/
├── Cargo.toml                       kampus-activity-<name>, kind module; depends on kampus-common, kampus-db,
│                                    kampus-module, kampus-activity and the core modules it uses
├── version.toml                     [requires]: activities, and the core modules it uses
├── src/settings/activities.rs       ACTIVITY_TYPES: its one declaration (code, kind, summary, icon, features, settings)
├── src/                             its tables, service, permissions and routes, when what people do is kept
├── tests/unit/conformance.rs        kampus_activity::conformance::problems(&MODULE) is empty
└── web/
    ├── package.json                 @kampus/activity-<name>, exports ./src/index.ts
    ├── src/index.ts                 export const activity: ActivityPlugin = { code: "activity_<name>", render, pages }
    ├── icons/<icon>.svg             its icon, `activity_<name>.<icon>`, unless it uses one of the client
    └── strings/en.json, es.json     activity_<name>.name, activity_<name>.about, activity_<name>.setting.<key>
```

The type has the code of its plugin. A plugin with several types is several plugins.

## The page of an activity

`/courses/{course}/activities/{module}` is the same for every type. The content of the course links to it, and so may anything that knows the course module. Around it are the head, the tabs and the index of the course. It shows, in order: the title with the icon and the name of the type, the tabs of the activity, the state of the person and the dates and limits **as they apply to them** (with their exceptions), the view of the type, and the activities before and after in the order of the content.

- Whoever does not see the course module, because it is hidden or its conditions hide it, finds no page.
- Whoever sees it and may not open it yet reads what they still need, condition by condition, from `GET /api/v1/activities/course-modules/{id}/requirements`. The view of the type is not rendered, and the API keeps its settings from them.
- Opening the page notes the view, which may complete the activity. It is noted in the browser, so a page read ahead is no visit. [Seen as another role](./README.md#seen-as-another-role) it is not noted, and the mark by hand cannot be pressed.
- A view that fails says so in its place, and the frame stays. A type the client does not have says that it is not available.

## The view

The view is a server component that receives `ActivityProps`: the course, the course module, its settings by key, the state of the person and the language of the reader. What it holds that answers a click is a client component, which asks the routes of the plugin through `@kampus/web/host/client`. It draws no title of its own: the page has it.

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

1. The declaration passes the conformance rules, and `tests/unit/conformance.rs` runs them.
2. Every route of the plugin asks `activities` for the course module as the caller sees it before it answers anything of it, so conditions and visibility hold there too.
3. What people do in it is exported and erased by its privacy handler.
4. The view and every page of its own read well empty, for whoever teaches and whoever learns, in light and dark and on a narrow screen.
5. Its strings exist in every language of the repository.
6. `tools/repo-check` is green: folder, package, imports.
