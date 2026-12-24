---
id: DEC-094
status: accepted
---

# DEC-094 The contract of activities is a declaration, and its work runs in the transaction of the core

- Date: 2026-12-24
- Context: DEC-044 fixed that a type of activity implements a typed, versioned contract, and DEC-092 that each type is a plugin. Until now a type declared its settings only, and nothing of what happens to a course module reached it: copying one with answers, starting a course again or taking it to another campus had no place to be done. Assignment, forum, quiz and the smaller activities all need the same things.
- Options considered:
  - Each type listens to the events of `activities` and does its part later. Simple to add, but a failure leaves a copy without its content, and an import cannot say that it did not work.
  - A trait each type implements, with one object per course module. It hides how many queries a list of course modules costs, and asks every type to write what most do not need.
  - A declaration of constants and functions, which the core calls in its own transaction, for all course modules at once where it lists them (chosen).
- Decision:
  - **One declaration.** `ActivityTypeDeclaration` says what a type is, what it supports, its settings, the grades it gives, what it does at each moment and what it tells in lists. What it does not name comes from `EMPTY`, so the contract grows without breaking a type. It carries the version of the contract it was written for.
  - **Work in the transaction.** `CourseModuleHooks` has a function for each moment: created, updated, copied, reset, deleted, export and import. The core calls it with its connection, and a failure undoes everything. `records` and `progress` declare the same functions for any course module, so the core of activities depends on neither.
  - **Settings before tables.** New kinds of settings, an instant, a decimal, text with files and a list of rows, cover what most types need. A type has tables only for what people do.
  - **Text with files in one place.** `activities` keeps the files of the texts of every type, with one area, one permission and one way of being read; a type declares the setting and does nothing else. Files are named by identifier and their addresses are made when they are shown, so an address that expires or a copy never breaks a text.
  - **Neutral export.** Each part is JSON with its own format number and no identifier that is not translated by the map given when it is brought in. What is written today is read by later versions; what a later version wrote is refused by its name.
  - **Lists cost the same however long.** What a type tells of its course modules is asked for all of them at once.
  - **One kit of tests.** `crates/activity/tests/support` runs the rules every activity keeps against the whole platform: visibility, conditions, permissions, being seen as another role, privacy, copy, starting again, the bin and the round trip of an export. A type gives it its settings and what a person does in it.
- Consequences: A type is a declaration, the tables of what people do, and its view. An activity started again keeps its exceptions, since they were granted for the person or the group and not for what was done; whoever does not want them removes them. The conditions of a course module are not in its export: they point to others, so whoever brings a whole course writes them once all are there. An installable plugin has the same moments through its host (DEC-096), when its type of plugin allows it.
- Affected artifacts: `kampus-module`, `kampus-activity`, `activities`, `records`, `progress`, `files`, the editor of a course, [activities](../../00-domain-model/activities.md), [activity plugins](../../03-design/plugins/activity.md).
