---
id: DESIGN-PLUGINS
status: accepted
---

# Plugins: types, folders and rules

A **plugin** extends Kampus at an extension point that a **plugin type** defines: a widget for pages, an activity for courses, an outline for the content of a course. A plugin of the core and an external one have the same structure, follow the same rules and are installed, upgraded and removed the same way (DEC-087, DEC-091, DEC-092). This guide is the reference for where each plugin goes and what it may depend on; there is one page per plugin type.

## The folder rule

Every plugin type has a crate of its own, and its plugins live inside it:

```text
crates/<type>/                 the plugin type: what its plugins declare and the rules they keep (kind `type`)
├── src/declaration/           the vocabulary of a plugin's declaration
├── src/conformance/           the rules every plugin passes, run by its own tests and by the server's
├── web/                       the contract of the web part of its plugins, when it has one
└── plugins/<name>/            one plugin: package `kampus-<type>-<name>`, component `<type>_<name>`
    ├── Cargo.toml             kind `module`; depends on core modules and on `kampus-<type>` only
    ├── version.toml           its version, maturity, the Kampus releases it works with and what it requires
    ├── src/                   the module layout: `lib.rs`, `module.rs`, `db/`, `permissions/`, `settings/`…
    ├── tests/unit/            at least `conformance.rs`, which runs the rules of its type on its descriptor
    ├── web/                   its web part, a package of the workspace: `@kampus/<type>-<name>`
    │   ├── package.json
    │   ├── src/index.ts       what it gives the web client
    │   └── strings/<lang>.json its texts, every key under `<type>_<name>.`
    └── assets/icon.svg        its icon, optional
```

The folder `plugins/` has the same name in every type. Adapters of the ports are the one exception, kept as they are: a port chooses one adapter by configuration (`crates/<port>/adapters/<name>`, DEC-086), while a type has many plugins working at once.

## Plugin types

| Type | Crate | Extension point | Plugins in the repository | State |
| --- | --- | --- | --- | --- |
| [Widget](./widget.md) | `kampus-widget` | Pages arranged as grids: the home, the page of a course (DEC-090) | welcome, text, catalogue, my courses, notifications, course content, course summary, course progress, course grades, upcoming, people online, left to do | built |
| [Outline](./outline.md) | `kampus-outline` | How the content of a course presents its sections and activities; the page of a course renders the outline the course chooses and gives it to the content widget (DEC-092) | sections (standard) | built |
| [Activity](./activity.md) | `kampus-activity` | What a course holds, something people do or read; the client opens each in a page with the same frame, and its plugin gives the view | — (the page of text and the file are of `activities`) | built |
| [Local](./local.md) | `kampus-local` | Listeners, jobs, routes, commands and rule actions with no place of their own on a page | — | built |
| Enrolment method | `kampus-method` (to come) | Ways into a course (DEC-040) | — | contract in `enrol` |
| Authentication | `kampus-auth` (to come) | Steps of the sign-in pipeline (DEC-030) | — | planned |
| Report | `kampus-report` (to come) | Reports over the data of the campus | — | planned |
| [Question](./question.md) | `kampus-question` | What a question of the question bank asks for and how it is graded (DEC-140) | description, multiple choice, true or false, short answer, numerical, matching | built |
| Theme | `kampus-theme` (to come) | Design tokens and assets, no code (RN-217) | — | planned |

A type whose contract still lives in a module (method in `enrol`) moves to its own crate when its first plugin arrives, in the same pull request.

## Dependencies: clear and one way

- A plugin depends on **core modules** and on **the crate of its type**, never on another plugin. `tools/repo-check` refuses anything else.
- Only `kampus-server` depends on plugins: its registry is written from the plugin folders by `tools/repo-check --fix`, after the core modules.
- When a plugin needs what another type offers, it asks the **core**, which owns the registry of that type: the content widget asks `courses` for the outline of the course, and the outline asks `activities` for how each activity shows. The core reuses its services, permissions, cache and events, so a plugin never reimplements them.
- The web part of a plugin imports only `@kampus/ui`, `@kampus/sdk` and the host API of the client: `@kampus/web/host` on the server and `@kampus/web/host/client` in the browser (a client component may still import types from the server host), with `@kampus/web/host/lists` in both for the addresses of its lists. The host exports only what plugins may rely on; the rest of the client may change at any time.

## Installing and removing

- A plugin of the repository is installed by its folder: the registries of the server and of the web client are written from the folders, so adding or removing a plugin is adding or removing its folder.
- Removing a plugin leaves the data that pointed to it unused, never broken: a layout skips a widget no plugin declares (RN-216). `kampus-server uninstall <type>_<name> --yes`, run with a build that no longer has it, deletes its tables, its data and the files of its areas.
- The server checks every plugin when it starts: its names, its version, the releases of Kampus it supports, what it requires and the rules of its type. One that breaks them stops the start with the list of problems.

## Plugins of other repositories

A plugin of another repository has the same structure, with `Cargo.toml` at the root of the repository or in a folder of it. `tools/plugins` brings it to the folder of its type and declares it in `plugins.toml`, with its address and its exact commit:

```bash
docker compose -f tools/plugins/compose.yaml run --rm plugins add https://example.org/kampus-widget-agenda.git --tag v1.0.0
```

| Command | What it does |
| --- | --- |
| `add <address> [--tag, --branch or --commit <version>] [--path <folder>]` | Brings a plugin and declares it |
| `update <package> [--tag, --branch or --commit <version>]` | Brings another version of it |
| `remove <package>` | Takes it out of the build |
| `fetch` | Brings every declared plugin again, at its commit |
| `list` | Says which there are |

Each writes the registries and the lock files too. Whoever runs the campus commits the folder of the plugin with `plugins.toml`, the registries and the lock files, so the build needs nothing from the repository of the plugin and is the same tomorrow; then builds both images as always. From there on it is a plugin like any other: its server half, its web part, its texts and its icons are found where those of the repository are.

- **Kampus by its address.** To build and test on its own, a plugin asks for the crates of Kampus by the address of the repository (`kampus-module = { git = "https://github.com/didactika/kampus", tag = "v0.1.0" }`). Two copies of a crate are two sets of types, which do not fit, so `tools/repo-check --fix` writes in the root `Cargo.toml` the `[patch]` that gives such a plugin the crates of the build.
- **Written in place.** A plugin may be written where it goes: a clone of its repository in `crates/<type>/plugins/<name>` is taken as a plugin of another repository because of its own `.git`, and `tools/plugins` never overwrites it.
- **Its own rules.** The headers of its files, and what the root of its repository holds, are of its authors; `tools/repo-check` checks the layout of its crate and what its web part imports.

## Seen as another role

Whoever may (`access.view_as`) sees a course or a category as another role would, without changing anything (RN-018). A plugin works there without doing anything of its own, as long as it keeps these rules:

- **Pass the actor on.** A route gives `caller.actor` to its service as it comes, and the service to `Access::check`, `Courses::enters`, `Activities::available_module` or whatever it asks. Building `Actor::Principal` again from the person asks what they may do as themselves, and shows it. A file area has `FileRead`, and `Actor::reading(read.principal, read.viewing)` gives who reads.
- **Read with `GET` and nothing else.** While somebody sees as another role the server refuses every other method, in every module, with `403` and `access.view_as_read_only`. A `GET` that keeps something, such as a visit, would keep it; a `POST` that only reads, such as a search with a long body, is declared with `Operation::while_viewing`.
- **What is personal is of the person who looks, or is nothing.** The role is of nobody: there are no answers, attempts or grades of "a learner" to show. What a plugin finds by the account of the caller is their own, and is usually empty: a view reads well empty.
- **Do not write by oneself.** A client component that saves, notes or asks for something to be made when it is drawn asks `useViewing` of `@kampus/web/host/client` first. What a person presses may stay as the role sees it: `explain` says why it was refused. `UploadField` already takes nothing.

The server tests check every route of the build, those of the plugins too: `no_route_changes_anything_for_whoever_sees_as_another_role`.

## Checklist for any plugin

1. The folder and the package follow the rule above, and `version.toml` says what it requires.
2. `tests/unit/conformance.rs` runs the rules of its type and passes.
3. Its texts are in `web/strings`, in English and in every language of the repository, under its prefix, and [name](../web/design-system.md#the-words-of-a-campus) what a campus may rename (`{courses.course}`) instead of writing it.
4. Its web part imports only the host API, and `tools/repo-check` is green.
5. Seen as another role it shows what that role sees and changes nothing.
6. Its page in this guide or the guide of its type says what it does, and the CHANGELOG says it arrived.
