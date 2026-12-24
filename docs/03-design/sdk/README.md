---
id: DESIGN-SDK
status: accepted
origin: requirements
sourceOfTruth: model
---

# Plugin SDK

The contract between Kampus and installable plugins (DEC-003, DEC-067 to DEC-069, DEC-096). A plugin is a **WebAssembly component** that exports the world of its type and imports only the interfaces of the campus, which are in [kampus.wit](../../../crates/plugin-host/wit/kampus.wit) and nowhere else. The crate `kampus-sdk` gives them to Rust, and the tool `kampus` starts, tests and packs a plugin ([below](#writing-a-plugin)). What a plugin may do and what is done against one that is hostile is in the [threat model](./threat-model.md); the rules of its life are in the [plugins domain model](../../00-domain-model/plugins.md).

![Plugin lifecycle](./lifecycle.svg)

## Two kinds of plugin

| | Native | Installable |
| --- | --- | --- |
| What it is | a crate of the repository, in `crates/<type>/plugins/<name>` (DEC-091, DEC-092) | a signed package with a component |
| How it arrives | built with the campus, with each release | uploaded to a running campus |
| What it may do | anything a module may | only what its capabilities open |
| Interface | its own React package | [views](#views) the campus draws |
| In administration | listed, with its version | listed, with its version, state, capabilities and failures |

Both add to the same registries, so a page, a course or a search sees no difference.

## Plugin types and their worlds

| Plugin type | World | Exports (what the plugin implements) | State |
| --- | --- | --- | --- |
| Widget | `widget-plugin` | `widget`: the view for a place and its settings, and what its actions do | runs |
| Local | `local-plugin` | `pages`: the view of each page and what its actions do | runs |
| Activity | `activity-plugin` | the activity contract of RN-075 | next |
| Outline, enrolment, authentication, report, question, theme | — | — | the name is kept; installing one answers that the campus does not run it yet |

Every world also exports `lifecycle` (installed, upgraded), `listener` (the events it declares it listens to) and `worker` (its jobs). The SDK answers the ones a plugin does not use.

## Interfaces of the campus

Each one is answered as whoever the plugin works for would be answered: what they may not see is as if it was not there.

| Interface | Gives access to | Capability | Risk |
| --- | --- | --- | --- |
| `context` | who the call is for, its scope, language, time zone and instant; new identifiers | always | |
| `permissions` | whether they hold a permission in a scope | always | |
| `settings` | the settings the plugin declares, as they apply in the scope | always | |
| `strings` | the texts of the plugin and the words of the campus (DEC-062, RN-212) | always | |
| `log` | lines of the log, with the plugin and the request beside them | always | |
| `storage` | the plugin's **own** tables: reads, and lists of changes made whole or not at all | `storage` | low |
| `events` | publishing the events it declares | `events` | low |
| `jobs` | the jobs it declares | `jobs` | low |
| `listener` (exported) | learning of the events it declares it listens to | `listen` | medium |
| `files` | files of its own, scanned and counted like any other (DEC-053) | `files` | medium |
| `courses` | courses as the person sees them | `read:courses` | medium |
| `people` | names of people as the person sees them | `read:people` | high |
| `http` | HTTPS requests to one host | `http:<host>` | high |

No interface gives SQL, the file system, environment variables, a clock other than the instant of the call, or the network outside `http`.

## Manifest

`kampus-plugin.toml`, read by [`Manifest`](../../../crates/plugin-host/src/manifest/mod.rs). What it does not declare does not exist, and what it does not know is an error.

| Part | Content |
| --- | --- |
| `[plugin]` | id (reverse domain), type, name, version, publisher, range of the SDK, licence, summary, homepage |
| `[capabilities]` | each capability with the reason an administrator reads |
| `[[permissions]]`, `[[settings]]`, `[[events]]`, `[[listeners]]`, `[[jobs]]` | what it adds, named without the name of the plugin, which the campus puts before them |
| `[widget]` | for a widget: whether a page holds one, its sizes by kind of page and its settings |
| `[[pages]]` | for a local plugin: its pages and the permission that opens each one |
| `[[migrations]]` | its tables, as steps that are never changed once published |

A column is `uuid`, `text`, `integer`, `decimal`, `boolean`, `date`, `timestamp`, `json`, or a reference to the campus: `account`, `course`, `course_module` or `scope`. A `uuid` may refer to another table of the plugin. A column of type `account` is personal data: when a person is erased, a row that needs it is deleted, and one where it is optional only loses it.

## Package

A `.kplugin` is a zip with these files and no others:

| File | Content |
| --- | --- |
| `kampus-plugin.toml` | the manifest |
| `component.wasm` | the component |
| `strings/<language>.json` | its texts, each key started by its name in the campus; `en` is needed and holds `<type>_<name>.name` |
| `icons/<name>.svg` | icons of paths in one colour, of which only the shapes are kept; `plugin` is the icon of the plugin |
| `signature.toml` | the public key of the publisher and the ed25519 signature |

What is signed is a list with the name and the SHA-256 of every other file, so nothing is added, changed or taken out. A package has 11 MiB at most, 200 files, and 14 MiB once expanded. How it gets to a campus is in [DEC-097](../../05-quality/decisions/DEC-097-life-of-an-installed-plugin.md).

## Limits

| Limit | Page | Background |
| --- | --- | --- |
| Computation | 1 000 million instructions | 50 000 million |
| Time | 5 s | 60 s |
| Memory | 64 MiB | 64 MiB |
| Asking the campus | 200 times | 5 000 times |
| Requests to the internet | 5 | 50 |
| Answer | 512 KiB | 512 KiB |

One read answers 500 rows and 4 MiB at most; one list holds 500 changes; a request and its answer have 1 MiB of body each and 10 seconds; a component has 10 MiB.

## Views

A plugin answers a view: a document that says what to show, which the campus checks and draws with its own components ([DEC-098](../../05-quality/decisions/DEC-098-views-of-installable-plugins.md)). A plugin sends no HTML, no styles and no scripts to the browser. The types, with what each field means, are the crate `kampus-view`; in JSON:

```json
{
  "version": 1,
  "title": "Register",
  "body": [
    { "kind": "facts", "items": [{ "label": "Group", "value": { "kind": "text", "text": "A" } }] },
    { "kind": "button", "text": "Close it", "press": { "action": "close", "input": { "day": "2027-01-31" } } }
  ]
}
```

| Elements | What they are |
| --- | --- |
| `heading`, `text`, `notice` | A title, a text whose line breaks are kept, something to notice with its tone |
| `number`, `day`, `moment` | Written as the person writes them; a moment in their time zone, or how long ago |
| `badge`, `progress` | A state with its tone; how much is done of what there is |
| `link`, `button` | To a path of the campus or a site by `https`; an action, with its weight and what is asked before |
| `row` | Several of those on one line |
| `image` | A file of the plugin in the scope of the call, with what it shows |
| `list`, `facts`, `table` | Things with where they lead and what goes at their end; names with values; rows and columns. A list and a table say how to reach their other pages |
| `form` | Fields of one kind each: `line`, `lines`, `number`, `day`, `moment`, `switch`, `one`, `several` |
| `section`, `columns` | Elements that belong together; elements side by side |

An action receives the `input` its button says; that of a form receives `{ "values": …, "input": … }`, with a value for each field. It answers another view, which takes the place of the one shown, a message, a page of the campus to go to, or several of them. To say what is wrong with a field it refuses with a problem of kind `invalid` whose `fields` name it: what the person wrote stays, with the reason under the field.

| Limit of a view | |
| --- | --- |
| Elements, and levels of one inside another | 5 000, and 6 |
| A text; a name, such as a label or a title | 10 000 characters; 300 |
| Columns of a table; options of a field | 20; 500 |
| What a button or a form says its action receives | 4 KiB |
| What a person sends with an action | 256 KiB |

Rendering changes nothing: `apply`, `publish`, `enqueue`, writing and removing files, and any request but a `GET` are refused while a plugin renders, and answered in an action. A view with neither title nor elements shows nothing, and a widget then leaves no room on its page.

| Where | The plugin receives |
| --- | --- |
| Widget, at its place on a page | The kind of page, its size in cells and the settings of that place, a translatable one in the language of the person |
| Page of a local plugin, at `/local/<name>/<page>/…` | The page, what follows it in the address, and the query. Without a page it is `index`; one with a permission opens only for who holds it, and a visitor is asked to sign in |

## Writing a plugin

A plugin is a crate that implements the trait of its type ([DEC-120](../../05-quality/decisions/DEC-120-writing-installable-plugins.md)):

```rust
use kampus_sdk::prelude::*;

struct Greeting;

impl Plugin for Greeting {}

impl Widget for Greeting {
    fn render(_: &Place) -> Result<View> {
        Ok(View::new().with(Text::new(text("hello"))))
    }
}

kampus_sdk::widget!(Greeting);
```

| Piece | What it is |
| --- | --- |
| `Plugin` | What every plugin answers: `installed`, `upgraded`, `happened` (its events) and `run` (its jobs). All of it is answered already |
| `Widget`, `Pages` | What a type shows (`render`) and what its actions do (`act`) |
| `caller`, `signed_in`, `may`, `setting`, `text`, `term`, `new_id`, `log` | The interfaces that are always there |
| `storage`, `files`, `courses`, `people`, `http` | Those a capability opens. A row is read into a structure and written from one |
| `Problem` | Why it does not do it, with its code and what is wrong with each field |
| `widget!`, `pages!` | Make a type the plugin |

| Command | What it does |
| --- | --- |
| `kampus plugin new <type> <name>` | Writes a plugin that works: the sample of the type under another name |
| `kampus plugin test [folder] [-- <name>]` | Runs its tests, or those with a name |
| `kampus plugin pack [folder] [--key <file>]` | Builds the component and makes the package, signed with a key |
| `kampus plugin key <file>` | Makes the key of a publisher and says the public one |
| `kampus plugin show <package>` | Says what a package is and what it asks for |

The tool is compiled from the repository with `cargo install`, or comes in an image that is built with one command from [`tools/kampus/Dockerfile`](../../../tools/kampus/Dockerfile): it carries the compiler, the SDK of that release and everything a new plugin is built with, so whoever has Docker needs nothing else, and the tests take seconds from the first time, without a network.

The tests run the package itself, built and read back as a campus does, in its engine and within its limits, on a campus in memory (`kampus_sdk_tools::Campus`): a test makes people, courses, permissions and settings, looks and acts as one of them, tells the plugin of events, runs its jobs, and reads its tables. What the harness does not imitate is the database, whose order of texts differs, and the rest of the campus.

The [samples](../../../samples/plugins) are a widget with the reminders of each person and a local plugin with a form, a list and a permission. They are what a new plugin starts from, and the tests of the server install and use them.

## Compatibility and tooling

- The SDK follows semantic versioning; interfaces only grow within a major version (RN-211), so a plugin built for 1.x runs on every later 1.y.
- The migration tool (`moodle2kampus`, DEC-006) targets these worlds.
