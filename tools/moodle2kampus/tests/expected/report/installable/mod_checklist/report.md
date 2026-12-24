# activity_checklist

Checklist.

Converted on 2026-12-24 from `mod_checklist` 2026010100 as an installable plugin of the type activity. Licence: GPL-3.0-or-later.

**The plugin cannot be used yet. About 43 % of the work is done, and a developer needs between 3 and 5 hours for the rest.**

### What is ready

- 3 places for its data, joined to the people and the courses they are about
- 1 permission, with the roles that hold it
- 1 language with its texts
- The personal data it keeps is given to its owner, and erased, when they ask

### What people lose

- What people wrote in it until now: bringing their data is a separate task

### What a developer has to do

- 4 pieces of what the plugin does, to write
- 5 things to do, listed below
- 8 things to check, listed below

## In detail

| What is left | How many | Hours |
| --- | ---: | ---: |
| Things to do | 5 | 1½ |
| Functions to write | 4 | 1 |
| Things to check | 8 | ½ |

| Files | How many |
| --- | ---: |
| To write | 1 |
| Partly converted | 0 |
| To check | 2 |
| Converted | 2 |
| Not needed | 0 |

## To do

- [ ] `kampus-plugin.toml`: A campus does not install plugins of the type activity yet: convert it as a native one, or wait for that type.
- [ ] `kampus-plugin.toml`: The permission view was denied to a role: an installed plugin only says who holds it, so whoever manages the campus denies it.
- [ ] `kampus-plugin.toml`: checklist.updated_at took the present instant by itself: the component gives it when it writes a row.
- [ ] `kampus-plugin.toml`: tick.created_at took the present instant by itself: the component gives it when it writes a row.
- [ ] `kampus-plugin.toml`: Write the component that answers for the plugin with the SDK, and put it in the package as component.wasm.

## Files

| File | State | Now in | What to know |
| --- | --- | --- | --- |
| `lib.php` | To write |  | The logic of the plugin. |
| `db/access.php` | To check | `kampus-plugin.toml` | Its permissions, with the roles that hold them. Something is to be checked. |
| `db/install.xml` | To check | `kampus-plugin.toml` | Its tables, with their foreign keys. Something is to be checked. |
| `lang/en/checklist.php` | Converted | `strings/en.json` | Its texts. |
| `version.php` | Converted | `kampus-plugin.toml` | Who the plugin is. |

## To check

- [ ] `db/access.php`: Whoever administers the platform or a campus holds every permission by its role, and not because nothing is asked of them.
- [ ] `db/install.xml`: Each row of checklist names its course module now, and goes with it: before, the course module named the row. Whoever brings data gives each row the course module whose instance it was.
- [ ] `db/install.xml`: tick names people in account_id and the plugin did not say it: it is exported and erased with the rest.
- [ ] `db/install.xml:7`: checklist.course has a foreign key now, and no row may name what is not there. Before bringing data, this lists those that do: select t.id from {checklist} t left join {course} r on r.id = t.course where r.id is null.
- [ ] `db/install.xml:10`: checklist.introformat is left out: checklist.intro is kept as HTML, the one format of rich text, and what was written in another one is turned into it when it is brought.
- [ ] `db/install.xml:20`: checklist_entry.checklist has a foreign key now, and no row may name what is not there. Before bringing data, this lists those that do: select t.id from {checklist_entry} t left join {checklist} r on r.id = t.checklist where r.id is null.
- [ ] `db/install.xml:32`: checklist_tick.entryid has a foreign key now, and no row may name what is not there. Before bringing data, this lists those that do: select t.id from {checklist_tick} t left join {checklist_entry} r on r.id = t.entryid where r.id is null.
- [ ] `db/install.xml:33`: checklist_tick.userid has a foreign key now, and no row may name what is not there. Before bringing data, this lists those that do: select t.id from {checklist_tick} t left join {user} r on r.id = t.userid where r.id is null.

## Left out

- `db/access.php:11`: mod/checklist:addinstance is not needed: whoever arranges a page or a course adds what it holds, with the permissions of the core.
