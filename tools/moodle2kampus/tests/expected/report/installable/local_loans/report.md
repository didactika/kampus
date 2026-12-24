# local_loans

Lends the things of a course and takes them back.

Converted on 2026-12-24 from `local_loans` 1.2.0 (2026050102) as an installable plugin of the type local. Licence: GPL-3.0-or-later.

**The plugin cannot be used yet. About 27 % of the work is done, and a developer needs between 11 and 22 hours for the rest.**

### What is ready

- 2 places for its data, joined to the people and the courses they are about
- 3 permissions, with the roles that hold them
- 3 settings
- 2 languages with their texts
- 2 designs of screens
- 1 schedule of a task in the background
- The personal data it keeps is given to its owner, and erased, when they ask

### What people lose

- 1 thing it did when something happened in the campus, which Kampus does not tell
- 1 type of notification, unless the campus sends it with a rule
- 2 operations that other systems could ask it for
- What people wrote in it until now: bringing their data is a separate task

### What a developer has to do

- 27 pieces of what the plugin does, to write
- 2 pages and scripts, to make again as screens of Kampus
- 1 file of tests, to write again
- 12 things to do, listed below
- 20 things to check, listed below

## In detail

| What is left | How many | Hours |
| --- | ---: | ---: |
| Functions to write | 27 | 7½ |
| Things to do | 12 | 4 |
| Things to check | 20 | 1½ |
| Pages and scripts | 2 | 1 |
| Decisions about what the platform did | 2 | ½ |
| Tests to write again | 1 | ½ |

| Files | How many |
| --- | ---: |
| To write | 14 |
| Partly converted | 4 |
| To check | 7 |
| Converted | 2 |
| Not needed | 3 |

## To do

- [ ] `db/upgrade.php:42`: Version 2026050100 changes rows: $DB->set_field('local_loans_loan', 'quantity', 1, ['quantity' => 0]). A new campus has none; whoever brings data from a version before it does the same with it.
- [ ] `lang/es/local_loans.php`: 11 texts are not in es: they are read in English until somebody writes them.
- [ ] `settings.php:47`: The setting secret is a secret, and settings are not encrypted: give it to the process in its environment, or keep it with `kampus_common::crypto`.
- [ ] `templates/items.mustache`: It starts a script (local_loans/items): what answers to a click is a component of the browser, with its own state.
- [ ] `kampus-plugin.toml`: The schedules of an installed plugin are in UTC, and at least five minutes apart: check their hours.
- [ ] `kampus-plugin.toml`: item.created_at took the present instant by itself: the component gives it when it writes a row.
- [ ] `kampus-plugin.toml`: item.updated_at took the present instant by itself: the component gives it when it writes a row.
- [ ] `kampus-plugin.toml`: An installed plugin has no operations of its own in the API; its pages and their actions take the place of: local_loans_get_items, local_loans_lend.
- [ ] `kampus-plugin.toml`: An installed plugin sends no notifications: publish an event for each of overdue, and let a rule of the campus tell people.
- [ ] `kampus-plugin.toml`: An installed plugin has no cache: read the data each time in place of lentcount.
- [ ] `kampus-plugin.toml`: Declare a page for what people open: the plugin had 2 views, which are in views/ as documents.
- [ ] `kampus-plugin.toml`: Write the component that answers for the plugin with the SDK, and put it in the package as component.wasm.

## What the platform did for it

| It used | In Kampus | State | Where | What to know |
| --- | --- | --- | --- | --- |
| `$DB->get_records_sql()` | `sqlx::query` | manual | `classes/manager.php:168` | Rewrite the SQL on the tables of the plugin; what it joined of others is asked to their modules. |
| `callback:extend_navigation_course` | `a menu or a tab of the client` | manual | `lib.php:23` |  |

## Functions

| It was | It is | State |
| --- | --- | --- |
| `local_loans\external\get_items::execute` (`classes/external/get_items.php:46`) | `get_items` in `src/service/operations.rs` | to write |
| `local_loans\external\lend::execute` (`classes/external/lend.php:48`) | `lend` in `src/service/operations.rs` | to write |
| `local_loans\task\send_reminders::execute` (`classes/task/send_reminders.php:34`) | `send_reminders` in `src/service/jobs.rs` | to write |
| `local_loans\observer::enrolment_deleted` (`classes/observer.php:27`) | `enrolment_deleted` in `src/service/listeners.rs` | to write |

## Files

| File | State | Now in | What to know |
| --- | --- | --- | --- |
| `amd/src/items.js` | To write |  | A script of the browser: a component does it, with its own state. |
| `classes/external/get_items.php` | To write |  | What an operation does: its types are written and its functions wait. |
| `classes/external/lend.php` | To write |  | What an operation does: its types are written and its functions wait. |
| `classes/manager.php` | To write |  | The logic of the plugin. |
| `classes/observer.php` | To write |  | The logic of the plugin. |
| `classes/period.php` | To write |  | The logic of the plugin. |
| `classes/task/send_reminders.php` | To write |  | What a job does: its functions are declared and wait to be written. |
| `db/caches.php` | To write |  | An installed plugin declares none of its own: see what does the same. |
| `db/messages.php` | To write |  | An installed plugin declares none of its own: see what does the same. |
| `db/services.php` | To write |  | An installed plugin declares none of its own: see what does the same. |
| `index.php` | To write |  | A page: a view of the client takes its place, with the data of an operation. |
| `lib.php` | To write |  | The logic of the plugin. |
| `pix/icon.svg` | To write |  | A picture or a resource: use an icon of the design system, or bring it. |
| `tests/manager_test.php` | To write |  | A test: write what it proves against the converted plugin. |
| `db/upgrade.php` | Partly converted | `kampus-plugin.toml` | The changes of its tables, inside the first upgrade step or after it. Something is left to do. |
| `lang/es/local_loans.php` | Partly converted | `strings/es.json` | Its texts. Something is left to do. |
| `settings.php` | Partly converted | `kampus-plugin.toml` | Its settings. Something is left to do. |
| `templates/items.mustache` | Partly converted | `views/items.json` | A view. Something is left to do. |
| `classes/privacy/provider.php` | To check |  | The campus exports and erases the accounts of its tables by itself. Something is to be checked. |
| `db/access.php` | To check | `kampus-plugin.toml` | Its permissions, with the roles that hold them. Something is to be checked. |
| `db/events.php` | To check | `kampus-plugin.toml` | Its listeners. Something is to be checked. |
| `db/install.xml` | To check | `kampus-plugin.toml` | Its tables, with their foreign keys. Something is to be checked. |
| `db/tasks.php` | To check | `kampus-plugin.toml` | Its jobs, with their schedules. Something is to be checked. |
| `lang/en/local_loans.php` | To check | `strings/en.json` | Its texts. Something is to be checked. |
| `templates/actions.mustache` | To check | `views/actions.json` | A view. Something is to be checked. |
| `classes/event/item_lent.php` | Converted | `kampus-plugin.toml` | An event it publishes. |
| `version.php` | Converted | `kampus-plugin.toml` | Who the plugin is. |
| `README.md` | Not needed |  | It is of the repository and not of the plugin. |
| `amd/build/items.min.js` | Not needed |  | It is built from another file. |
| `styles.css` | Not needed |  | The design system gives the look. |

## To check

- [ ] `classes/privacy/provider.php:34`: People are exported and erased by the tables that name them. If the plugin exported or erased anything else, such as files, add it to `src/privacy`.
- [ ] `db/access.php`: Whoever administers the platform or a campus holds every permission by its role, and not because nothing is asked of them.
- [ ] `db/events.php`: Listeners run after the change is kept, in the background and perhaps more than once: what they do twice has to be the same as once.
- [ ] `db/install.xml`: item names people in modified_by and the plugin did not say it: it is exported and erased with the rest.
- [ ] `db/install.xml:7`: local_loans_loan.itemid has a foreign key now, and no row may name what is not there. Before bringing data, this lists those that do: select t.id from {local_loans_loan} t left join {local_loans_item} r on r.id = t.itemid where r.id is null.
- [ ] `db/install.xml:8`: local_loans_loan.userid has a foreign key now, and no row may name what is not there. Before bringing data, this lists those that do: select t.id from {local_loans_loan} t left join {user} r on r.id = t.userid where r.id is null.
- [ ] `db/install.xml:12`: local_loans_loan.timedue was 0 when it had no value, and is empty now: compare it as such.
- [ ] `db/install.xml:27`: local_loans_item.courseid has a foreign key now, and no row may name what is not there. Before bringing data, this lists those that do: select t.id from {local_loans_item} t left join {course} r on r.id = t.courseid where r.id is null.
- [ ] `db/install.xml:31`: local_loans_item.descriptionformat is left out: local_loans_item.description is kept as HTML, the one format of rich text, and what was written in another one is turned into it when it is brought.
- [ ] `db/install.xml:34`: local_loans_item.visible is yes or no now; if it took more values than 0 and 1, make it a number again.
- [ ] `db/install.xml:35`: local_loans_item.usermodified was 0 when it named nothing, and is empty now.
- [ ] `db/install.xml:35`: local_loans_item.usermodified has a foreign key now, and no row may name what is not there. Before bringing data, this lists those that do: select t.id from {local_loans_item} t left join {user} r on r.id = t.usermodified where r.id is null and t.usermodified <> 0.
- [ ] `db/messages.php:19`: overdue was offered to whoever holds local/loans:view; a notification goes to whom the plugin sends it.
- [ ] `db/services.php:36`: The service "Register of loans" was a list of functions with its own tokens: an account of a service has a token with the permissions it needs.
- [ ] `db/tasks.php:19`: local_loans\task\send_reminders ran at a time chosen at random; it runs by 28 7 * * 1-5.
- [ ] `db/tasks.php:19`: local_loans\task\send_reminders runs by 28 7 * * 1-5 in UTC, and not in the time zone of the server.
- [ ] `db/upgrade.php:27`: The first upgrade step has the tables as they are now, with what these versions changed: 2026030200, 2026050100.
- [ ] `lang/en/local_loans.php`: These texts had HTML, which is taken out: overduebody.
- [ ] `settings.php`: The settings are set for the platform and for each campus; add a level to a setting when a category or a course may have its own value.
- [ ] `templates/actions.mustache`: help was written as HTML: it has to be rich text the server cleaned, or a view of its own.

## Left out

- `db/events.php:23`: Nothing publishes core\event\course_viewed. Looking is not an event; progress knows who opened an activity.
