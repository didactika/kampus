---
id: DES
status: draft
origin: requirements
sourceOfTruth: model
---

# Design

## Architecture

A modular monolith of one crate per module, in dependency levels, with service APIs, domain events and declared contributions; one image with three roles. See [architecture.md](./architecture.md) (DEC-015 to DEC-020) and the shared conventions in [foundations.md](./foundations.md) (DEC-021 to DEC-026).

## Design classes

![Design classes](./class-diagram.svg)

## Components

![Components](./components/components.svg)

The modules and their dependency levels: a module calls only lower levels, and learns about higher ones through events. The full table and the rules are in [architecture.md](./architecture.md#modules).

## Data model

![Data model](./data-model/data-model.svg)

Names in the data models are **logical** (`module.table`); the installation prefix, `kmp_` by default, goes on the module schema (DEC-039): `courses.group` is `kmp_courses.group` on PostgreSQL and `kmp_courses_group` on dialects without schemas. The rules every data model follows, the linter and the common anti-patterns ruled out are in the [data model conventions](./data-model/conventions.md) (DEC-014, DEC-079, DEC-080); the overview above shows each schema and how many foreign keys link it to the modules before it.

Per module: [access](./data-model/access.md), [identity and users](./data-model/identity.md), [courses](./data-model/courses.md), [enrolment](./data-model/enrolment.md), [activities](./data-model/activities.md), [materials](./data-model/materials.md), [choice](./data-model/choice.md), [survey](./data-model/survey.md), [forum](./data-model/forum.md), [assignment](./data-model/assignment.md), [question bank](./data-model/questions.md), [records](./data-model/records.md), [progress](./data-model/progress.md), [files](./data-model/files.md), [events](./data-model/events.md), [notifications](./data-model/notify.md), [calendar](./data-model/calendar.md), [settings](./data-model/settings.md), [tasks](./data-model/tasks.md), [reports](./data-model/reports.md), [privacy](./data-model/privacy.md), [languages](./data-model/i18n.md), [integrations](./data-model/integrations.md), [customisation](./data-model/customise.md), [plugins](./data-model/plugins.md).

## API

OpenAPI fragments per module, following DEC-025 and DEC-026: [access](./api/access.openapi.yaml), [identity and users](./api/identity.openapi.yaml), [courses](./api/courses.openapi.yaml), [enrolment](./api/enrolment.openapi.yaml), [activities](./api/activities.openapi.yaml), [materials](./api/materials.openapi.yaml), [choice](./api/choice.openapi.yaml), [survey](./api/survey.openapi.yaml), [forum](./api/forum.openapi.yaml), [assignment](./api/assignment.openapi.yaml), [question bank](./api/questions.openapi.yaml), [records](./api/records.openapi.yaml), [progress](./api/progress.openapi.yaml), [files](./api/files.openapi.yaml), [events](./api/events.openapi.yaml), [notifications](./api/notify.openapi.yaml), [calendar](./api/calendar.openapi.yaml), [settings](./api/settings.openapi.yaml), [tasks](./api/tasks.openapi.yaml), [privacy](./api/privacy.openapi.yaml), [languages](./api/i18n.openapi.yaml), [integrations](./api/integrations.openapi.yaml), [customisation](./api/customise.openapi.yaml), [plugins](./api/plugins.openapi.yaml).

## Web client

![UI modules and extension points](./web/ui-modules.svg)

Shell, UI module contract, extension points, data and quality: [web client](./web/README.md) (DEC-004, DEC-074, DEC-076, DEC-089). How every screen looks and behaves: [Kampus design system](./web/design-system.md) (DEC-013, DEC-089). The documentation for every role and the help inside the product: [handbook](./handbook/README.md) (DEC-011, DEC-077, DEC-078).

## Plugins

The types of plugin, the folder of each, what a plugin may depend on and the checklist of each type: [plugins guide](./plugins/README.md), with [widget plugins](./plugins/widget.md).

## Plugin SDK

![Plugin lifecycle](./sdk/lifecycle.svg)

Plugin types and their worlds, host interfaces, manifest and lifecycle: [plugin SDK](./sdk/README.md), with the interfaces in [kampus.wit](../../crates/plugin-host/wit/kampus.wit) and what is done against a hostile one in its [threat model](./sdk/threat-model.md) (DEC-003, DEC-067 to DEC-069, DEC-096).

## Converting plugins

The program that turns a plugin of another platform into one of Kampus, how it reads it and what it writes: [moodle2kampus](./moodle2kampus/README.md) (DEC-006, DEC-095).

## Module layout

The descriptor every module exposes and the folders every module crate follows: [module layout](./module-layout.md) (DEC-015, DEC-087).

## Infrastructure ports

![Infrastructure ports](./ports/ports.svg)

The contract of each port, its adapters and its configuration: [infrastructure ports](./ports/README.md) (DEC-009, DEC-065, DEC-066).

## Deployment

![Deployment](./deployment/deployment.svg)

## Use-case realizations

| ID | Use case | Sequence |
| --- | --- | --- |
| | | |

## Project configuration

See [project-configuration.md](./project-configuration.md).
