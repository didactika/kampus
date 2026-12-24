---
id: DEC-096
status: accepted
---

# DEC-096 Each call of an installable plugin is an instance of its own, answered by the campus as its caller

- Date: 2026-12-24
- Context: DEC-003, DEC-067, DEC-068 and DEC-069 say what an installable plugin is; the plugins of the repository became native crates since then (DEC-091, DEC-092). The host has to be built where the code is today, and a sandbox is only as good as its smallest hole.
- Options considered:
  - One crate with the engine, its tables and its API, as first designed; it could not be used by the tests of a plugin without a campus.
  - Instances kept alive between calls; faster, and what one person leaves in memory is there for the next one.
  - The engine as a foundation without tables, an instance per call from a pool, and the lifecycle in a module of its own (chosen).
- Decision:
  - **Two crates.** `kampus-plugin-host` reads manifests, checks components and runs them; it has neither tables nor routes, and asks a `Platform` for everything of the campus. `kampus-plugins` is the module with the lifecycle, the tables and the API, and gives the platform of a real campus. The harness of the tests of a plugin is another platform, in memory.
  - **An instance per call.** A component is compiled once per process and instantiated for each call from a pool; nothing in its memory outlives the call. What a plugin remembers, it keeps in its tables.
  - **Four limits per call**: computation (fuel), memory of all its memories together, time on the wall and how many times it asks the campus for something. Instances give way every few milliseconds, so one that never ends does not keep a processor. A page has 5 seconds, background work one minute.
  - **No system interface.** A component imports only `kampus:plugin` interfaces; one that asks for WASI, or for an interface whose capability was not granted, is not loaded. Every call is checked again when it is made.
  - **Changes are a list.** A plugin has no open transaction: it hands over a list of changes that is made whole or not at all, with the events and the jobs that follow from it, so an event is never told of what was not kept (DEC-016).
  - **References to the campus are types of column**: `account`, `course`, `course_module` and `scope`, always with their rows deleted with what they refer to. A column of type `account` is personal data, exported and erased by the campus itself; a plugin has no privacy handler that could forget something.
  - **No code when it is removed.** `lifecycle` tells a plugin that it was installed or upgraded; removing deletes its schema and files without asking it, since a plugin that fails must still be removable.
  - **A plugin has an id and a name.** The id (`org.example.register`) is the same for ever and says who publishes it; `<type>_<name>` (`local_register`) is its name in the campus, as for native plugins: it starts its permissions, settings and texts, and names its schema (`kmp_local_register`). An installed plugin cannot take the name of a native one.
  - **Views are documents** in JSON with a published schema, checked by the host: WIT has no recursive types. The SDK gives builders, so nobody writes them by hand.
  - **One source of the interfaces**: `crates/plugin-host/wit/kampus.wit`, which the host, the SDK and the documentation read.
  - **Types.** `widget` and `local` run first, then `activity`; the other types keep their name, and installing one says it is not run yet.
- Consequences:
  - A faulty plugin leaves nothing behind, at the cost of some microseconds per call.
  - The worlds of the types not built yet are not published: a contract is written with the code that keeps it.
  - `kampus:host/data` becomes `courses` and `people`, small and explicit; more reading interfaces are added when a plugin needs them.
- Affected artifacts: `crates/plugin-host`, `crates/plugins`, `crates/sdk`, the [plugin SDK](../../03-design/sdk/README.md), its [threat model](../../03-design/sdk/threat-model.md), the [plugins domain model](../../00-domain-model/plugins.md).
- Refines: DEC-067, DEC-068, DEC-069.
