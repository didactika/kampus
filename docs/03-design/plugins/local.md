---
id: DESIGN-PLUGINS-LOCAL
status: accepted
---

# Local plugins

A local plugin is what a campus adds to Kampus with no place of its own on a page: the exchange with the system of its academic office, a register that other systems read, a task of every night, an action for the rules. It lives in `crates/local/plugins/<name>`, built on `kampus-local`. The [plugins guide](./README.md) has the rules every plugin keeps.

## What it may declare

Whatever a module may: tables, permissions, settings, services, jobs with their schedules, events, listeners, routes, commands, rule actions, notifications, file areas and privacy handlers. It declares no widget, no outline and no type of activity: those have a type of their own, so an administrator finds each thing where it is shown.

## Structure

```text
crates/local/plugins/<name>/
├── Cargo.toml                       kampus-local-<name>, kind module; depends on kampus-common, kampus-db,
│                                    kampus-module, kampus-local and the core modules it uses
├── version.toml                     [requires]: the core modules it uses
├── src/                             the module layout: only the folders it needs
├── tests/unit/conformance.rs        kampus_local::conformance::problems(&MODULE) is empty
└── web/strings/en.json, es.json     local_<name>.name, local_<name>.setting.<key>, its notifications
```

It has no web package: its settings are shown by the administration from their declaration, with the texts of `web/strings`.

## Checklist

1. The declaration passes the conformance rules, and `tests/unit/conformance.rs` runs them.
2. Every route checks a permission of its own, and every job may run twice.
3. Its strings exist in every language of the repository.
4. `tools/repo-check` is green.
