---
id: DOM-PLUGINS
status: accepted
origin: requirements
sourceOfTruth: model
---

# Plugins

Module `kampus-plugins` (level 7, [architecture](../03-design/architecture.md#modules)), on the engine of `kampus-plugin-host`. Installable plugins are **WebAssembly components** that implement one plugin type's WIT world and call the host only through the capabilities they declare and the campus grants (DEC-003). A plugin declares its contributions in a **manifest**, exactly like a native module (DEC-015). The SDK contract is in the [plugin SDK](../03-design/sdk/README.md). Requirements RF-100, RF-102; RNF-011, RNF-012; decisions DEC-067 to DEC-069, DEC-096 and DEC-097. Native plugins are built with the campus (DEC-091, DEC-092) and are listed with the installed ones; they come and go with its releases.

![Plugins domain model](./plugins.svg)

## Entities

| Entity | Level | Definition | Key attributes |
| --- | --- | --- | --- |
| Plugin | 1 | An installable extension identified by a reverse-domain id, of one plugin type; `<type>_<name>` is its name in the campus | id, type, name, publisher, state, why it is disabled, installed at |
| Plugin version | 1 | One released build of a plugin: component, manifest, signature | Plugin, version, SDK range, digest, signature, manifest |
| Plugin type | 2 | A kind of plugin with its WIT world and extension points (widget, local, activity; outline, enrolment, authentication, report, question and theme keep their name until they are run) | code, world, SDK version |
| Capability | 2 | A host interface or resource a plugin may use: its tables, its events, its jobs, the events of others it listens to, files, courses, people, HTTPS to one host | code, interface, risk |
| Capability grant | 2 | The campus's approval of one capability for one installed version | Plugin version, Capability, at |
| Publisher | 1 | Who signs plugins the campus trusts, by its key; several keys may carry one name | name, key |
| Plugin migration | 3 | A forward-only schema step of a plugin's own tables, applied by the host | Plugin, sequence, checksum, applied at |
| Plugin failure | 4 | A trap, timeout or resource limit hit by a plugin call | Plugin, version, interface, kind, at, detail |

## Business rules

| ID | Rule |
| --- | --- |
| RN-203 | A plugin version is taken only when it is signed with a key the campus trusts for the publisher it names (or every campus allows unsigned packages, for development), and its SDK range includes the host's SDK version. A plugin goes on with the publisher it came from, never from signed to unsigned, and always to a newer version. |
| RN-204 | The manifest declares the plugin type, the capabilities it needs and every contribution (permissions, settings, events, listeners, jobs, pages, the widget, tables); what it does not know is an error, and undeclared host calls fail. What it shows is a document of the elements the campus knows, which the campus checks and draws; no markup, style or script of a plugin reaches a browser. |
| RN-205 | Installing or upgrading shows the requested capabilities with their risk; the plugin runs only after an administrator grants them, all of them and with a recent sign-in (RN-032), as trusting a publisher and removing a plugin need; an upgrade that asks for more capabilities waits for a new grant while the previous version keeps running. |
| RN-206 | A plugin owns only its own tables, in its own schema with the installation prefix (DEC-039); it reads other data only through host interfaces, which apply the caller's permissions (DEC-017). |
| RN-207 | Plugin migrations are forward-only, applied in the transaction that installs the version, and recorded with a checksum; a published step that changed is refused, and a failed one leaves the previous version as it was. |
| RN-208 | Every call into a plugin runs in an instance of its own, with limits on computation, memory, time and how many times it asks the campus for something; a call that only shows something changes nothing; a failure ends that call only, is recorded as a failure, and repeated failures disable the plugin and alert the administrators (RNF-012). |
| RN-209 | Disabling a plugin stops its listeners, jobs, pages and widgets at once; its deliveries are paused (RN-142); its data, its settings and its permissions are kept, and the accounts in its tables are still exported and erased; enabling it resumes them. |
| RN-210 | Removing a plugin deletes its tables and files after confirmation, without running any of its code, and keeps an audit entry; its id and its name stay its own; the accounts in its tables are exported and erased by the campus while it is installed; content that referenced it (course modules of an activity plugin) is shown as unavailable, never broken. |
| RN-211 | Host interfaces are versioned with the SDK; within a major SDK version changes are additive only, so a plugin built for 1.x runs on every 1.y host (RNF-011). |

## Contracts

| Kind | Items |
| --- | --- |
| Service API | `upload`, `grant` (installs or upgrades), `discard`, `enable`, `disable`, `remove`, `plugins`, `plugin`, `failures`, `trust`, `distrust`, `widget_view`, `widget_act`, `page_view`, `page_act`, `names` |
| Host interfaces | WIT packages of the [plugin SDK](../03-design/sdk/README.md) |
| Events published | `plugins.installed`, `plugins.enabled`, `plugins.disabled`, `plugins.upgraded`, `plugins.removed`, `plugins.failed`, `plugins.publisher_added`, `plugins.publisher_removed` |
| API | [plugins.openapi.yaml](../03-design/api/plugins.openapi.yaml) |
| Data | [plugins data model](../03-design/data-model/plugins.md) |
