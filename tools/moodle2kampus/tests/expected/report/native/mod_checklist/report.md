# activity_checklist

Checklist.

Converted on 2026-12-24 from `mod_checklist` 2026010100 as a native plugin of the type activity. Licence: GPL-3.0-or-later.

**61 % is done. Between 1 and 2 hours of a person are left.**

| What is left | How many | Hours |
| --- | ---: | ---: |
| Functions to write | 4 | 1 |
| Things to check | 4 | ½ |

| Files | How many |
| --- | ---: |
| To write | 1 |
| Partly converted | 0 |
| To check | 2 |
| Converted | 2 |
| Not needed | 0 |

## Files

| File | State | Now in | What to know |
| --- | --- | --- | --- |
| `lib.php` | To write |  | The logic of the plugin. |
| `db/access.php` | To check | `src/permissions/mod.rs`, `src/permissions/templates.rs` | Its permissions, with the roles that hold them. Something is to be checked. |
| `db/install.xml` | To check | `src/db/steps.rs` | Its tables, with their foreign keys. Something is to be checked. |
| `lang/en/checklist.php` | Converted | `web/strings/en.json` | Its texts. |
| `version.php` | Converted | `Cargo.toml`, `version.toml`, `src/module.rs` | Who the plugin is. |

## To check

- [ ] `db/access.php`: Whoever administers the platform or a campus holds every permission by its role, and not because nothing is asked of them.
- [ ] `db/install.xml:7`: checklist.course has a foreign key now, and no row may name what is not there. Before bringing data, this lists those that do: select t.id from {checklist} t left join {course} r on r.id = t.course where r.id is null.
- [ ] `db/install.xml:10`: checklist.introformat is left out: checklist.intro is kept as HTML, the one format of rich text, and what was written in another one is turned into it when it is brought.
- [ ] `db/install.xml:20`: checklist_entry.checklist has a foreign key now, and no row may name what is not there. Before bringing data, this lists those that do: select t.id from {checklist_entry} t left join {checklist} r on r.id = t.checklist where r.id is null.

## Left out

- `db/access.php:11`: mod/checklist:addinstance is not needed: whoever arranges a page or a course adds what it holds, with the permissions of the core.
