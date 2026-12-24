# widget_notice

Notice.

Converted on 2026-12-24 from `block_notice` 2.0 (2026040100) as an installable plugin of the type widget. Licence: GPL-3.0-or-later.

**The plugin cannot be used yet. About 43 % of the work is done, and a developer needs between 2 and 3 hours for the rest.**

### What is ready

- 1 setting
- 1 language with its texts

### What people lose

Nothing that is known.

### What a developer has to do

- 4 pieces of what the plugin does, to write
- 2 things to do, listed below

## In detail

| What is left | How many | Hours |
| --- | ---: | ---: |
| Functions to write | 4 | 1 |
| Things to do | 2 | ½ |

| Files | How many |
| --- | ---: |
| To write | 2 |
| Partly converted | 1 |
| To check | 0 |
| Converted | 2 |
| Not needed | 0 |

## To do

- [ ] `version.php`: It needs local_loans: convert that one first, and say it in `version.toml` when it has something this one asks for.
- [ ] `kampus-plugin.toml`: Write the component that answers for the plugin with the SDK, and put it in the package as component.wasm.

## Files

| File | State | Now in | What to know |
| --- | --- | --- | --- |
| `block_notice.php` | To write |  | The logic of the plugin. |
| `edit_form.php` | To write |  | A form: its fields are of the dialog or of the settings that take its place. |
| `version.php` | Partly converted | `kampus-plugin.toml` | Who the plugin is. Something is left to do. |
| `db/access.php` | Converted | `kampus-plugin.toml` | Its permissions, with the roles that hold them. |
| `lang/en/block_notice.php` | Converted | `strings/en.json` | Its texts. |

## Left out

- `db/access.php`: These are not needed: whoever arranges a page or a course adds what it holds, with the permissions of the core.
  - line 11: block/notice:addinstance
