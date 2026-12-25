---
id: DOM-CUSTOMISE
status: accepted
origin: requirements
sourceOfTruth: model
---

# Customisation

Module `kampus-customise` (level 2, [architecture](../03-design/architecture.md#modules)). Everything a campus may change without code is **data resolved through the scope hierarchy** (platform → tenant → category → course → section → activity → user, DEC-008): terminology, custom fields, layouts and navigation, themes, rules and workflows, and feature flags. Settings live in `kampus-settings` (DEC-059), message texts in `kampus-i18n` (DEC-062) and notification templates in `kampus-notify` (RN-150); all of them use the same resolution, history and packaging. Requirements RF-004, RF-006, RF-115, RF-118; decisions DEC-070 to DEC-073.

![Customisation domain model](./customise.svg)

## Entities

| Entity | Level | Definition | Key attributes |
| --- | --- | --- | --- |
| Term | 2 | A declared domain word (course, section, teacher, grade…) with its grammatical forms per language | code, module, forms |
| Term override | 2 | The campus or scope's word for a term in a language | Term, scope, language, forms |
| Custom field | 1 | A typed field added to an entity kind in a scope | entity kind, scope, code, type, validation, visibility, required, sort key |
| Custom field value | 1 | The value of a custom field for one entity | Custom field, entity id, value |
| Layout | 2 | The widgets of a page kind placed on its grid, either in a scope or as the body of a page template, never both | page kind, scope or template, locked, version |
| Page template | 2 | A named arrangement of a page kind that a scope gathering others (platform, tenant, campus, category) gives to an audience instead of its own layout | owner scope, page kind, code, names per language, position (priority), locked (its layout), version |
| Template audience | 3 | Who or what a page template reaches: accounts picked, holders of a role in a scope or below it, places (a category or a course), course groups, group sets, system groups; each kind is kept, with a foreign key, by the module that owns what it names | template, target |
| Widget placement | 2 | One widget on a rectangle of cells of a layout, with its settings | Layout, widget, column, row, width, height, settings, visibility |
| Navigation menu | 2 | A menu as data: items, links to pages or URLs, visibility by permission | scope, menu kind, items |
| Theme | 2 | A set of design tokens (colour, typography, spacing, radius, motion) for a scope | scope, tokens, parent, version |
| Rule | 1 | When an event happens and conditions hold, run actions | scope, trigger, conditions, actions, enabled, owner |
| Rule run | 4 | One evaluation of a rule: event, result, actions done, error | Rule, event, outcome, at |
| Feature flag | 2 | A declared feature switch with its value per scope | code, module, default, scope values |
| Customisation package | 3 | An exported set of customisations to import into another campus or scope | kinds, contents, version, checksum |

## Business rules

| ID | Rule |
| --- | --- |
| RN-212 | Terms are declared by modules with grammatical forms (singular, plural and, where the language has it, gender); messages refer to terms by code and by the form the sentence needs, which the grammar of each language writes (articles, contractions, agreement), so a renamed term is right in every sentence. What the server says by itself, such as a mail, uses the declared words. |
| RN-213 | Every customisation is resolved from the most specific scope up and returns its origin; a level may lock a kind for the levels below (as RN-165). |
| RN-214 | Custom fields are typed (text, number, date, choice, multiple choice, boolean, file, reference to an account), validated on write, and stored as typed values with a foreign key to the field and owned through each module's link table, like files (RN-127), so there is no polymorphic owner. |
| RN-215 | Custom field visibility and editing follow permissions (`customise.field.view`, `.edit`) per field; private fields never reach the API or exports of people without them. |
| RN-216 | Layouts and menus are data validated against the grid of the page kind, the widgets installed and the sizes each declares for the page kind (DEC-090); an unknown or disabled widget is skipped, never breaks the page; teachers change course layouts within what the campus allows. |
| RN-217 | Themes are design tokens validated against the token schema: seed colours from which the colour roles of a light and a dark scheme are grown, each keeping the contrast of WCAG 2.2 AA (RNF-003); a theme whose roles would still fail it is refused; the client applies them as CSS custom properties without code. |
| RN-218 | Rules have a typed trigger (a declared event type), typed conditions and typed actions declared by modules (enrol, notify, set progress, add to group, set a grade category, call a webhook); free code is not allowed. |
| RN-219 | Rule actions run as jobs after commit with the permissions of the rule's owner; a rule chain is limited in depth (RN-141) and a rule cannot trigger itself; every run is recorded. |
| RN-220 | Feature flags are declared by modules with a default; a disabled feature hides its routes, UI modules and contributions in that scope, and its data is kept. |
| RN-221 | Customisations are exported and imported as packages validated against the target's declarations; an import shows the differences first and applies them in one transaction, recorded as one change. |
| RN-222 | Every customisation change records who, when, before and after, and publishes `customise.changed`, which invalidates the caches of the resolved values on every node. |
| RN-325 | A campus has a time zone (`customise.time_zone`), its own or the one of the platform. What is counted by days or by months uses its days, UTC while nobody chose one. It also tells dates and times to whoever chose none in their profile; while there is none, each person reads the time of their device. |
| RN-223 | A page template is a layout that belongs to no scope. Its body is validated like any layout (RN-216). It is owned by a platform, tenant, campus or category; a template of a personal page kind only by a platform, tenant or campus. |
| RN-224 | A template of a personal page reaches people: accounts picked, holders now of a role in a scope or below it, people with any role in a category or course or below it, members of course groups, of the groups of a group set, of system groups. A template of any other page reaches the pages under its places. Every audience lies inside the owner scope. Each kind is a link table of the module that owns its target (RN-214); deleting the target removes it from the audience. |
| RN-225 | For whom it reaches, the template stands in for the layout of its owner scope, along with that layout's locks; then RN-213 applies unchanged. An own arrangement beats an unlocked template; a locked template beats it without deleting it; the template's locked widgets hold over the scopes below its owner; locks of scopes above the owner still hold over the template. A template never stands in on the page of its owner scope itself. |
| RN-226 | Within an owner scope and a page kind, templates are in an explicit order and the first that reaches wins. The order is rewritten as a whole, so two templates never share a place. Templates of different owners never compete by order: each stands in at its owner's level and RN-225 decides. |
| RN-227 | A role counts only through grants valid now; a role an enrolment grants counts while the enrolment grants it. Roles that hold implicitly, with no grant, are refused as audiences. |
| RN-228 | Previewing a page as a person resolves it as RN-225 does for them, with the person's permissions on each widget, read-only. It needs `customise.layout.manage` in the page's scope, and it never shows the person's data: widgets that show personal data render a sample. |
| RN-229 | Applying a template in bulk discards the own arrangements of its page kind saved in the scopes it reaches (the person's own scope, or the page's): in chunks, as a job, recorded as one change. It never deletes a template nor a layout of a scope in between. |
| RN-230 | A personal page of a scope is read only by its owner or by who may arrange it there. |

## Invariants

- Exactly one of `layout.scope_id` and `layout.template_id` is set.
- A template's layout has the template's page kind, through a composite foreign key, and a template has at most one layout.
- What resolves by scope (export, import, removal, the layouts of a path) never sees a template.
- Every change of a template publishes `customise.changed` with kind `template` and records who, before and after (RN-222).

## Contracts

| Kind | Items |
| --- | --- |
| Service API | `term` (code, scope, language), `fields_for` (entity kind, scope), `set_field_value`, `layout` (page kind, scope), `layout_for` (page kind, scope, previewed person), `menu`, `theme`, `rules`, `flag` (code, scope), `export`, `import`, `templates`, `template`, `create_template`, `update_template`, `delete_template`, `order_templates`, `template_layout`, `set_template_layout`, `set_audiences`, `reach`, `apply_template` |
| Ports | `ScopeOwners` (who owns the scope of a person, and the scopes of people), `Audiences` (the course groups, group sets and system groups of templates, kept by courses and users) |
| Jobs | `customise.apply_template` (one at a time per template) |
| Contributed by every module | Terms, entity kinds that accept custom fields, page kinds and widgets, rule triggers, conditions and actions, feature flags |
| Events consumed | every declared event type, for rules |
| Events published | `customise.changed`, `customise.rule_failed` |
| API | [customise.openapi.yaml](../03-design/api/customise.openapi.yaml) |
| Data | [customisation data model](../03-design/data-model/customise.md) |
